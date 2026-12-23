# Transfusion (`xf`): design note

Status: draft for review. Style: [STYLE.md](STYLE.md). Tools: [TOOLCHAIN.md](TOOLCHAIN.md). No
engine code exists yet. Two protocol models do; see [Assurance](#assurance).

## Summary

Transfusion is an embedded, ordered key-value store. It runs under a log that the caller owns, such
as a replicated log, and turns log records into immutable tables on disk.

- **Deterministic.** Replicas that apply the same records hold byte-identical tables. Comparing one
  hash shows whether two replicas agree.
- **No write-ahead log.** The caller's log is the only one. After a crash the caller replays the
  records since the last durable root.
- **Checkpoints are cheap.** A root is a small manifest that names immutable tables by the hash of
  their content. Checkpoints, exports and new replicas all use that one mechanism.
- **Replicas can share old data.** The aim is for a new machine to fetch a manifest, download the
  small upper levels, replay the end of the log, and read the rest from shared storage on demand.
- **Merge operators and compaction filters are supported,** because Restate depends on both.

The first use to aim for is Restate's partition store, which runs RocksDB under its own log today.
Full RocksDB compatibility is not a goal.

## Scope and terms

One store holds one partition: one ordered key space, one writer, any number of local readers.

| term | meaning |
|---|---|
| LSN | `u64` position of a record in the caller's log. LSNs strictly increase; gaps are allowed. Zero precedes every record. |
| record | One log entry: an LSN and a batch of writes, applied atomically. |
| entry | What a table or memtable holds for a key: a value, a delete, or a merge operand. |
| operand | An argument to the merge operator, waiting to be combined with an older entry. |
| memtable | The in-memory, sorted writes of one cycle. *Active* while it takes writes, *frozen* after. |
| table | An immutable, sorted file, named by the BLAKE3 hash of its bytes. |
| flush table | The frozen memtable written as a table. |
| level | A set of tables whose key ranges do not overlap. Level 1 is the newest. |
| manifest | The list of a root's tables, with its LSN, configuration, and format and operator versions. |
| root | The state a manifest describes. The *root hash* is the BLAKE3 hash of the manifest. |
| cycle | The run of records between two roots. Its end depends only on the records. |
| define, publish | A root is *defined* when its content is fixed, and *published* when it would survive a crash. |
| `lsn_durable` | The LSN of the newest published root. |
| checkpoint record | A record that asks for the cycle to end after it. |

**Out of scope for v1:** transactions, several key spaces in one store, range deletes, values stored
apart from keys, compression, custom key order, and any write that is not in the log.

## Guarantees

1. **Determinism.** Two stores created with the same configuration that apply the same records
   define the same roots, with equal root hashes. Commit grouping, thread timing, memory pressure,
   local readers, crashes and restarts do not change them.
2. **Reads.** A read returns the result of applying every record up to its snapshot, in order, then
   the filter. It does not depend on what compaction has done.
3. **Recovery.** After a crash, opening the store gives the newest published root. Replaying the
   records after `lsn_durable` gives the state an uninterrupted store would have.
4. **Snapshots.** A snapshot's contents never change, and holding one never changes a root.
5. **Corruption is reported.** A read never returns data whose checksum does not match.
6. **Progress.** If the caller supplies a checkpoint record, every record up to it becomes durable
   without further writes, provided storage keeps working.

## What the caller must provide

1. **One ordered log.** Records arrive in LSN order. Only committed records are applied, because the
   store cannot undo one.
2. **Retention.** The caller keeps every record after `lsn_durable`. Trimming to the applied
   position instead loses data (see `log_contract_tests.blood`).
3. **Record boundaries.** The caller may commit many records together, but passes each one
   separately. Otherwise replicas that group commits differently would end cycles at different
   records.
4. **Checkpoint records.** A log that may go quiet needs one now and then. Without it, the last
   records never become durable and the log can never be trimmed. It must be a log record, not a
   local call, so that every replica ends the cycle at the same place.
5. **One set of operators.** Every replica runs the same merge operator and filter versions. A
   change takes effect through a log record; see [Configuration](#configuration-and-versions).
6. **Every write in the log.** Maintenance and migrations included.

### Fault model

| fault | response |
|---|---|
| Crash or restart at any point | Tolerated. |
| Unsynced data lost or torn | Tolerated. |
| Failed sync | The store stops. The caller reopens it and replays. |
| Corrupt or missing table | Detected and reported. Repair from another copy is later work. |
| Disk full | The store reserves the space it needs to reopen and replay, and stops accepting records before using it. |
| Merge operator or filter that is not deterministic | Not tolerated. Comparing root hashes detects it. |
| Machine that lies about a completed sync | Not tolerated. |

## How it works

### One cycle

```text
cycle n      records → active memtable → (cycle ends) → flush table n
cycle n+1    first half:   flush table n → L1,   L2 → L3,   L4 → L5
             second half:  L1 → L2,   L3 → L4
```

1. **Apply.** Each record goes into the active memtable.
2. **Compact.** Meanwhile the store compacts the tables named by the previous root, including its
   flush table. It never compacts the memtable that is taking writes. Work is done in slices after
   each record.
3. **End.** The cycle ends after the first record at which any of these is true:
   - the memtable has received `memtable_bytes_max` bytes;
   - the cycle has `cycle_records_max` records;
   - the record is a checkpoint record.
4. **Define.** The memtable freezes. Its table and the cycle's compaction outputs define a new root.
5. **Publish.** In the background: write the flush table, sync every new file, then publish the
   manifest.

The next cycle starts at once. If it reaches its end before this root is published, `apply` waits on
that record. The cycle still ends at the same record. At most one root is ever waiting, which bounds
memory, disk use and replay.

**Bytes received** counts every write, including one that replaces an earlier write in the same
cycle. It therefore depends on the records alone, and it also bounds the memtable's memory.

### Choosing what to compact

A cycle has two halves. The first merges the previous cycle's flush table into level 1, and moves
data from each even level into the level below. The second does the same for odd levels. No level is
both a source and a target in the same half, so the jobs in a half are independent.

`plan` is a pure function of the manifest, the half and the keys in the flush table:

- **Flush table:** merge it only with the level 1 tables that receive at least one of its entries.
  The others stay as they are, even inside its key range, so a cycle with few writes rewrites few
  tables.
- **Other levels:** while a level is over its limit, choose a table to move down. Take the one with
  the fewest overlapping bytes below it per byte of its own. Break ties by lowest key.
- **Limits** apply to a level's bytes and to its table count, so many small tables cannot build up.
- **Move without rewriting** when a table overlaps nothing below. A table moving to the bottom must
  also hold no deletes and no operands, because those are resolved there.

Comparisons use integers only.

### Merging

`merge` is a pure function of its input tables, the operators, and whether the output is the
*bottom* for its keys. It is the bottom when no deeper level overlaps the job's key range.

For each key, entries combine from oldest to newest:

| older | newer | result |
|---|---|---|
| anything | value | the newer value |
| anything | delete | delete |
| value | operand | `apply(value, operand)` |
| delete | operand | `apply(none, operand)` |
| operand | operand | `combine(older, newer)` |

At the bottom, what is left is resolved: a delete disappears, and an operand becomes `apply(none,
operand)`. The filter then sees each remaining value and may drop it.

Outputs are cut into tables by encoded size. The last two are balanced, so that small tails do not
build up.

### Pacing

Each half's outputs become visible at a fixed record. For the first half, it is the first record at
which the cycle has used half of either limit, bytes or records. For the second half, it is the
record that ends the cycle. A cycle that ends early makes both visible, in order, at its last
record. Doing the work sooner changes nothing. If it is late, the record that reaches that point
waits for it.

After each record, the store does enough work to keep the fraction of the half's job completed at or
above the fraction of the half that has passed. A checkpoint record that arrives early makes the
store finish both halves at once. That is the longest pause, and one cycle's work bounds it.

### Reads

A read looks in the active memtable, then the newest cycle's writes that are not yet in level 1 (the
frozen memtable, or its flush table once written), then each level, newest first. It stops at the
first value or delete, and combines any operands found on the way. Reads also apply the filter: a
value that `keep` rejects reads as absent. When compaction drops it is therefore never visible.
Table indexes stay in memory, so a lookup reads at most one block from the flush table and one per
level.

A snapshot is an LSN plus references to both memtables and to the tables visible at that LSN, the
flush table included. The memtable keeps every version of a key, so a snapshot reads the newest
version at or below its LSN. Old memtables and tables stay until no snapshot needs them. Snapshots
have a maximum age in cycles, because each one holds memory and disk space. A snapshot past that age
fails with `SnapshotTooOld`.

### Recovery

Opening a store:

1. Read the newest published manifest and verify its hash.
2. Delete every table file it does not name. A leftover may be torn even though its name is right,
   so it is never trusted.
3. Return the store and `lsn_durable`. The caller replays from the next record.

There is no other recovery path. A half-finished compaction is discarded, and replay repeats it with
the same result.

### Deleting tables

A table may be deleted only when nothing needs it. It is needed while any of these names it: the
published root, the newest defined root, the cycle in progress (tables visible now, and outputs
still being built), or a snapshot. Deleting at *define* rather than *publish* would lose data in a
crash; `root_lifecycle_tests.blood` finds that in 12 steps.

This rule covers one store's own directory. Deleting from storage shared by several machines needs a
protocol of its own. Until it is designed and checked, nothing is deleted from shared storage.

### Export and sharing

To export a root, upload the tables the target does not have, then its manifest. The target is any
store of named blobs: a directory first, object storage later.

To open an exported root, fetch the manifest and the upper levels. Other tables are fetched when
first read, verified against their name, and kept in a local cache. The cache never affects what
compaction produces, only how long it takes.

### Configuration and versions

Everything that changes stored bytes is in the manifest: format version, size limits, level limits,
and an identifier and version for the merge operator and the filter. A store refuses to open a
manifest whose operators it does not have. An old operator version stays in the code while any root,
export or replayable record uses it.

A configuration change is a log record. It takes effect at the end of its cycle, so every replica
switches at the same LSN. The caller sends it only once every replica runs code that supports the
new version.

Settings that do not change stored bytes, such as cache size, are local.

## Interface

A sketch to show the shape. Names and types settle in M1.

```blood
pub fn Store.create(config: Config, operators: OperatorSet) -> Store
pub fn Store.open(operators: OperatorSet) -> (Store, Lsn) fails { OpenError }
pub fn Store.open_exported(
    root: RootHash,
    operators: OperatorSet,
) -> (Store, Lsn) fails { OpenError }

pub fn Store.apply(mut store: Store, lsn: Lsn, batch: Batch) fails { ApplyError }
pub fn Store.root_published(store: Store) -> (RootHash, Lsn)

pub fn Store.snapshot(store: Store) -> Snapshot
pub fn Snapshot.get(snapshot: Snapshot, key: [u8]) -> Option<Bytes> fails { ReadError }
pub fn Snapshot.scan(snapshot: Snapshot, from: [u8], to: [u8]) -> Scan
```

- **`Batch` holds `put`, `delete`, `merge`, `checkpoint` and `configure`.** It checks sizes when it
  is built, before the record reaches the log. `apply` checks them again, because the log is outside
  input.
- **`OperatorSet` holds operators by identifier and version.** Replay can cross a version change, so
  it needs the old version up to that point and the new one after.
- **There is no `checkpoint()` or `flush()` call.** A local call could end a cycle on one replica
  only.
- **`apply` fails in three ways, and callers must not confuse them.**
  - `Rejected`: the record itself is invalid. Every replica rejects it the same way, and the store
    is unchanged. The caller must then apply an empty batch at the same LSN. Skipping it silently
    would give replicas different record counts, and so different roots.
  - `Stopped`: this machine failed, for example because its disk is full or a sync failed. The
    record is still valid. The caller must reopen the store and replay, and never skip the record.
  - `OutOfOrder`: the LSN is at or below the applied one. The store is unchanged, and the caller has
    lost its place. Replay starts exactly after `lsn_durable`.

### Merge operators and filters

```blood
pub trait Operators {
    fn apply(ops: Self, key: [u8], value: Option<[u8]>, operand: [u8]) -> Bytes
    fn combine(ops: Self, key: [u8], older: [u8], newer: [u8]) -> Bytes
    fn keep(ops: Self, key: [u8], value: [u8]) -> bool
}
```

The store decides when to call these, so each has a law to obey:

- **Operands may be combined before they are applied:** `apply(apply(v, a), b) == apply(v,
  combine(a, b))`.
- **`combine` is associative:** `combine(combine(a, b), c) == combine(a, combine(b, c))`.
- **A dropped value must act as absent:** if `keep` rejects `v`, then `apply(v, a)` must equal
  `apply(none, a)`.
- **Always return, within the size limit.** Operators have no `fails`. All replicas run the same
  operator on the same bytes, so one that traps stops all of them, and replay stops them again.

A property test for these laws ships with the interface, so that every operator can be checked
before use.

## Sizing

All figures here are estimates. M3 replaces them with measurements.

Preset `Config.small_partition()`:

| parameter | value | why |
|---|---|---|
| `memtable_bytes_max` | 32 MiB | One flush. At 50 MB/s of writes, a cycle lasts about 0.7 s. |
| `cycle_records_max` | 65,536 | Bounds replay when records are tiny. |
| `table_bytes_target` | 8 MiB | Small enough to fetch on demand. |
| `block_bytes_target` | 16 KiB | One read per level. |
| level 1 limit | 128 MiB | Four memtables. |
| growth factor | 8 | As in TigerBeetle. |
| levels | 5 | About 585 GiB in total: 128 MiB, 1, 8, 64 and 512 GiB. |

- **Disk writes.** With full memtables and keys spread evenly, up to about 42 bytes written per byte
  received: 1 for the flush, 5 for level 1 and 9 for each of four deeper levels. Tables that overlap
  little cost much less. Small cycles can cost more per byte: 65,536 records of 100 bytes make a 6
  MiB flush, which can still touch all 128 MiB of level 1, about 20 times its size. At 50 MB/s of
  incoming writes, 42 bytes per byte is about 2.1 GB/s, which is too much for many disks. This is
  the figure most likely to change the design.
- **Reads.** A lookup reads at most one block from the flush table and one per level. Bloom filters
  would avoid most of these and are the first optimization to consider.
- **Memory.** At most two memtables (64 MiB): the active one, and the frozen one until its root is
  published. Table indexes, the cache and snapshots add to this.
- **Replay.** At most the current cycle and one unpublished root: 64 MiB of writes.
- **Manifest.** About 200 bytes per table. A 100 GiB store has about 12,800 tables and a 2.6 MB
  manifest, or about 0.08 bytes per byte received in a full cycle. A cycle that ends early still
  writes the whole manifest. Above that size the manifest should be split; see [Open
  questions](#open-questions).

## Assurance

| claim | now | required before production | coverage today |
|---|---|---|---|
| The caller never trims a record it still needs | exhaustive check of a model | same, plus conformance with the store | logs of up to 6 records |
| A published root is always readable after crashes | exhaustive check of a model | same, plus conformance, plus simulated power loss | 3 cycles, 2 crashes, 324 states |
| Every record becomes durable, even on a quiet log | exhaustive check of a model, under fair scheduling | same, plus simulation | 3 cycles, 2 crashes |
| Same records, same root hash | none | by construction: `plan` and `merge` have no `needs` and their package sets `caps: []`, so the compiler rejects I/O, clocks and randomness; plus property tests | none |
| Reads match the records applied | none | property tests against a sorted map | none |
| Merging in any grouping gives the same reads | none | Lean proof, plus conformance | none |
| Snapshots never change, and never change a root | none | property tests | none |
| Compaction work per record is bounded | none | proof or exhaustive check of `plan`, plus measurement | none |
| Corruption is always reported | none | fault injection on every byte of a small store | none |
| Old formats stay readable | none | golden files for every format version | none |

Each model has planted bugs that it must catch. They show that the properties can fail.

### Trusted computing base

- **The Blood compiler and runtime.** They are pre-alpha. The log makes the store rebuildable, which
  limits the damage, and tests run on both of Blood's engines where they can.
- **`pkg/verify`,** for every model result.
- **BLAKE3,** in that two different tables never share a hash.
- **The file system,** in that a synced file and a renamed manifest survive a crash. The models
  assume that publishing a manifest is atomic.
- **The caller's merge operator and filter.**

## Alternatives considered

| decision | rejected | why | reconsider when |
|---|---|---|---|
| Start a new engine | Extend Blood's `pkg/kv` | About 12,000 lines, with its own log. Its compaction appears to run in whole steps after a flush. | We need most of its features. |
| Flush at the end of each cycle | Keep the frozen memtable only in memory, as TigerBeetle does | One extra write per byte buys a root that covers every record in its cycle, and a single recovery path. | Disk writes turn out to be the limit. |
| End cycles by bytes, records or a checkpoint record | A fixed number of records, as in TigerBeetle | Our records vary in size, so a fixed count does not bound memory. | Never, while sizes vary. |
| Snapshots pin tables | Keep old versions in tables, as RocksDB does | A local reader would change what compaction writes. | Never: it breaks determinism. |
| Name tables by content | Number them | Hashes give verification, sharing and comparison at once. | Hashing shows up in profiles. |
| `combine` is required | Keep lists of operands | Bounds the entry for each key and keeps `merge` simple. | An operator we need cannot implement it. Known risk for M5: Restate's operator for virtual-queue metadata has no partial merge. |
| Filter only at the bottom | Filter at every level, as RocksDB does | Dropping a value higher up could expose an older one. | Garbage takes too much space. |
| Whole-store manifest | Log of manifest changes | One small file to verify, copy and compare. | Stores grow past about 100 GiB. |

## Milestones

For review. Each one answers a question. If the answer is no, we stop and rethink.

| | build | done when |
|---|---|---|
| **M0** | This note and the two protocol models | The design is reviewed. |
| **M1** | In-memory engine: memtable, tables as bytes, `plan`, `merge`, snapshots, a counter operator and a drop-zero filter | The M1 tests below pass on random workloads. |
| **M2** | Compaction in slices | Root hashes match M1 for any slicing, and work per record stays within a stated bound. |
| **M3** | Files, publishing, recovery | It survives simulated power loss at every step, and meets a speed target set before measuring. |
| **M4** | Export to a directory, open on demand. This is v1. | A new process opens a large store after fetching only the manifest and upper levels, then reaches the same root hash. |
| **M5** | Rust binding, run beside RocksDB in Restate's partition store | Reads agree on a real workload. |

**M1 tests**

1. Reads match a sorted map.
2. The same records give the same root hash, however commits are grouped.
3. Reopening from any root and replaying gives the same later roots.
4. Holding snapshots changes no root, and each snapshot still reads its own data.
5. Merges and filters give the same reads as applying every record to the sorted map.

**After v1:** object storage, sharing compaction results between machines, deleting shared tables,
bloom filters and compression.

## Open questions

1. **Size limits.** How large may a key and a value be? A single record must fit well inside a
   memtable. Restate's real sizes should decide this.
2. **Speed target for M3.** Which workload, on which machine, and how close to RocksDB?
3. **Is the write cost acceptable?** If not, the options are a larger memtable, fewer levels or a
   smaller growth factor.
4. **Range deletes.** Restate uses a few. Can the caller scan and delete instead?
5. **Values the filter never sees.** A table that moves to the bottom without being rewritten skips
   the filter, so its garbage can stay indefinitely. Reads hide it, but it takes space.
6. **Manifest size.** Splitting it into pieces named by content would let unchanged parts be reused.
