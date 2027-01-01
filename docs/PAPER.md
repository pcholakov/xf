# `xf`: A Deterministic Embedded Key-Value Store

*`v0.0.7`, with formats `XFM8` and `XFT5` · Benchmarks on AWS Graviton5 local NVMe (`m9gd.2xlarge`) of `dc4a3a9` (`compare/`) and `aed53f6` (`kv-bench`), plus historical x86-64 cohorts (`09c47fe` on `i7i.4xlarge` NVMe/EBS; `4b6e164`, `00b32c7`, and `a91f37b` on faster EBS) · Two 24-hour soaks passed (`721945b`, `a8d1c93`) and a 6-hour LazyFS power-cut soak passed (`487f668`); no release has had a 24-hour soak yet.*

## 1. Design Objectives and Thesis

**`xf` is a deterministic, embedded, ordered key-value store for distributed databases and replicated systems.** Replicas must converge. The design puts byte-identical replicas, crash safety, and predictable compaction work ahead of peak burst throughput and local convenience.

Embedded log-structured merge-tree (LSM) stores such as RocksDB, Pebble, and Badger buffer writes in memory. They flush those writes into sorted, immutable table files (SSTables), then merge tables across levels in background threads. This merge process is compaction. These stores can provide durability through a write-ahead log (WAL), and flush thresholds and compaction schedules can differ between nodes.

A replicated state machine under Raft, Paxos, or Viewstamped Replication already has a durable, ordered log. Its entries carry monotonically increasing log sequence numbers (LSNs). Running a conventional LSM-tree underneath it can add three costs:

1. **Divergent physical layouts.** Background compaction can produce different table files and stall at different times on replicas holding the same logical state. Comparing replicas or shipping incremental state then requires extra machinery above the store.
2. **Compaction debt and back-pressure tuning.** Conventional LSM-trees absorb write bursts by letting background compaction lag behind up to configured limits on level-0 (L0) files and pending compaction bytes. Tuning those slowdown triggers and rate limiters for a given disk and workload is difficult; when a burst lasts longer than expected, writes stall while compaction catches up.
3. **Duplicate durability.** The caller logs and replicates every write, yet the store maintains its own WAL, recovery path, and local file numbering.

**`xf` makes table layout and cycle boundaries deterministic.** It takes ordered log records with strictly increasing LSNs and writes immutable tables whose filenames derive from their contents. The implementation uses [Blood](https://github.com/anomalyco/blood), with a C interface (`embed/`) and a Rust binding (`rust/`).

The store has five properties:

- **Byte-identical replicas.** Two stores with the same configuration and operator implementations that apply the same records build identical tables and root hashes. This holds regardless of thread scheduling, batching, local readers, cache size, memory budgets, helper threads, or crash points.
- **Compaction paced by the log.** Compaction runs in fixed slices on a schedule set by the log, paying each cycle's work on time instead of accumulating debt. If a helper thread or disk falls behind, `Store.is_waiting` signals the caller to pace incoming records. A machine-checked Lean 4 proof bounds the compaction backlog for every valid configuration and any key distribution.
- **Content-addressed roots.** A root is the store state described by a manifest. The manifest lists its tables, LSN, configuration, and format and operator versions. The root hash is the BLAKE3 hash of that manifest. Every table's filename is the BLAKE3 hash of its tail (index, Bloom filter, footer), and the index stores a hash of every block. These hashes support end-to-end corruption detection, O(1) replica comparison, and incremental exports.
- **One log.** `xf` keeps no separate WAL. The caller's log is the only log: `apply` can return before a record reaches disk, `lsn_durable` reports what survives a crash, and the caller replays every record after `lsn_durable` on restart.
- **One set of memory budgets for many stores.** Stores on one node can share an `Env`. It budgets their memtables, snapshots, block cache, table metadata, and large compaction steps together (Section 5). These budgets bound the engine memory that `Env` counts, not the size of the process.

### Where `xf` fits—and where it doesn't

`xf` expects one ordered log per store:

- **Good fit:** Replicated state machines with one ordered log per store that replay committed records after a crash. Examples include Raft/Paxos/Viewstamped Replication state machines, partitioned tablet or region stores, and replicated coordination metadata.
- **Needs a buffer above the engine:** Systems that apply uncommitted state speculatively and may need to undo recent writes (for example, stream processors or storage servers that keep uncommitted suffixes in memory). `xf` applies only committed records and has no internal undo path.
- **Poor fit:** Systems where thousands of independent consensus groups share one local storage engine, page servers that read state at arbitrary past LSNs, and non-replicated local caches that want unlogged writes or local flushes.

### What `xf` explicitly gives up

The caller must accept six constraints:

- **No local, unlogged writes.** Every write that must stay consistent with replicated state must go through the log. This includes index backfills and online migrations.
- **No local `flush()` or `checkpoint()`.** Ending a cycle on one node would give it a different root from its replicas. Checkpoints are log records.
- **Deterministic, non-expanding merge operators.** Operators must be associative. A merge result must contain no more bytes than its inputs together.
- **Fixed-version protocol.** Changes to stored bytes must take effect at an agreed LSN in the log, not at process restart. This includes changes to configuration limits, operator versions, and compression format.
- **No burst debt.** Because `xf` pays each cycle's compaction on schedule instead of accumulating debt, it applies back-pressure sooner rather than absorbing long bursts. In the single-store runs of `09c47fe` in Section 9, initial bulk fill takes 122 s versus RocksDB's 66 s on NVMe, and 174 s versus 71 s on EBS. In the runs of `a91f37b` on a faster EBS volume, it takes 66 s versus 48 s.
- **Pre-alpha compiler in the trusted computing base (TCB).** Blood (`0.0.30`) is pre-alpha. The store can rebuild if the caller retains sufficient log history or a usable export. Recovery still relies on Blood.

---

## 2. Determinism by Construction

Local state can change stored bytes: a hash map iterates in random order, a cache miss changes compaction timing, or a reader pins an SSTable and alters a merge decision.

`xf` separates the state machine from filesystem operations:

| Package | Role | Allowed effects |
|---|---|---|
| `engine/` (`xf`) | State machine: in-memory sorted writes (memtables), pacing, compaction planning, merging, snapshots, block cache, table format | `caps: []`; file access goes through `TableFiles`. Tests may use more (`test_caps`). |
| `disk/` (`xf.disk`) | Durability: directory locking, write/sync ordering, `fsync` failure handling, recovery, open-file cache, exports | `caps: [.Fs]` + a foreign-function interface (FFI) for `fsync` (`disk/sync_once.blood`) and for read-ahead hints (`disk/read_ahead.blood`). |

Blood checks service requirements at compile time. The production code of `engine/` has no clock, filesystem, or scheduler capability, and its functions ask only for `TableFiles` and `Operators`. [`engine/package.blood`](../engine/package.blood) permits those capabilities in tests: the proof test can write its cases to a file, and the slot tests run threads. Most tests of whole stores provide only `TableFiles` and `Operators`, so they would stop compiling if the store asked for a clock.

Inside `engine/`, three design choices keep local state from changing stored bytes:

1. **Budgets count logical entry bytes, never compressed file bytes.** Record limits, table cuts, level limits, and compaction work count each entry as `9 + key.len + body.len` bytes (`ENTRY_HEADER_BYTES`). Only the end and the progress of a cycle count it as `26 + key.len + body.len` (`cycle_cost`), which is closer to what a memtable needs for it. A cycle's progress decides how much compaction work falls due, but that work is itself counted with 9. Changes to compression or local caching cannot shift cycle boundaries.
2. **Snapshots retain old tables instead of storing old versions inside tables.** Keeping old versions inside SSTables (as RocksDB does) lets local reader timing change compaction output. In `xf`, snapshots hold references in `ReadState` (`engine/read_state.blood`). Local memory and disk caps (`LocalOptions`) and the budgets of a shared `Env` (Section 5) limit that retention. Old snapshots expire with `SnapshotTooOld` rather than alter table contents.
3. **Deterministic encoding.** `TableBuilder`, `BlockBuilder`, and the LZ4 compressor (`engine/compress.blood`) live inside `engine/` with no external C compression library. The encoder produces deterministic bytes. The decoder checks block structure and output length. It also rejects a non-zero match-length nibble in the final token (`9ded860`).

### Why Blood

Blood provides compile-time restrictions, runtime contracts, and allocation-budget tests. Its effect layers let tests replace services without writing mock implementations:

1. **Capability-enforced determinism (`caps: []` + `needs`).** The service boundary described above keeps the engine's dependencies explicit.
2. **Effect layers (`SyncOnce`, `MemoryOnly`, and fault simulation).** Effect layers replace filesystem operations in tests and specialize sync behavior in production. `disk/sync_once.blood` overrides only `Fs.sync` in ten lines, forwarding the rest with `..`. It calls Linux `fsync` without retrying `EINTR`. In `disk/read_views.blood`, `get_in_memory` and `visit_in_memory` use a `MemoryOnly` layer that returns `WouldBlock` without requesting `std.sys.Fs`. Crash and fault tests run the same `xf.disk.Store` over `Turns.Disk` and `Nemesis`.
3. **Linear capabilities (`linear` types + `DiskPermit` + `errdefer`).** `Store`, `Reader`, `Snapshot`, `Scan`, `Loan`, `Export`, `Directory`, and `DiskPermit` are `linear`: forgetting to release a snapshot, close a store, or return a lent compaction job does not compile. When a store becomes multi-threaded, `Directory.share` consumes the initial `DiskPermit` linearly (`disk/turn.blood`). Only `take_turn` and `try_turn` can then lend a write permit. `take_turn` waits for its turn; `try_turn` returns `false` if another thread has it. Both carry the open unfinished table file from one piece to the next. On a failure, they close that file and set `state.failure` to reject all later writes. The runtime lock (`DiskLock`) serializes mutations:

   ```blood
   pub linear struct DiskPermit {
       priv dir: str,
       priv unfinished: Unfinished,
   }

   pub fn Directory.share(move d: Directory) -> (SharedDirectory, DiskTurn) needs { std.sys.Fs } {
       let Directory { path, lock, permit } = move d
       let p = permit
       unfinished_close(mut p.unfinished)
       DiskPermit.drop(move p) // Exclusive startup permit gone for good.
       let turn = DiskTurn.new(path)
       (SharedDirectory { path, lock }, turn)
   }
   ```

4. **Refinement types, runtime contracts, and trapping arithmetic.** Cycle progress has a bounded type: `type Progress = u64 where self <= PROGRESS_FULL` (`engine/config.blood`). Free functions carry runtime `requires`/`ensures` contracts. Assertions stay active in release builds. Plain integer arithmetic traps on overflow instead of silently wrapping offset or budget calculations.
5. **Deterministic `@budget` runtime traps.** Hot-path tests in `engine/tests/allocation_tests.blood` count allocations, buffer copies, and machine-independent instruction steps. The annotation `@budget(max_heap_allocs: 0, max_buffer_copies: 0, max_steps: 200_000)` traps when a test exceeds a budget. These checks catch accidental copies and algorithmic regressions without relying on timing measurements.
6. **In-language model checking and refinement (`pkg/verify`).** Bounded state-space exploration (`explore`), code-to-model refinement (`refine`), and concurrent linearizability checks (`linearizable`) live in Blood beside the production code (`disk/tests/publish_conformance_tests.blood`, `disk/tests/lifecycle_conformance_tests.blood`), to check that the implementation matches its models within the tested cases. A linearizability check asks whether concurrent operations admit a valid sequential order that respects their real-time order.

---

## 3. Cycle-Scheduled Compaction and the Backlog Proof

### One cycle

Writes accumulate in an active memtable until the log determines a cycle boundary:

- the cycle's entries count for `memtable_bytes_max` bytes (32 MiB in `Config.default()`), where each counts for its key, its body and 26 more,
- the cycle reaches `cycle_records_max` records (65,536), or
- a record sets `is_checkpoint = true`.

When a cycle ends, its memtable freezes and the next cycle begins immediately. At most one unpublished root may wait. If a record would end the next cycle before the previous root is durable, the store publishes that root first.

```mermaid
flowchart LR
    R["Cycle n: records"] --> AM["Active memtable n"]
    AM -->|"cycle ends"| FM["Frozen memtable n"]
    FM -->|"Cycle n+1, 0 to 1/16"| FL["Flush table n (defines root n)"]
    FL -->|"First half, 1/16 to 1/2"| H1["flush n → L1, L2 → L3, L4 → L5"]
    H1 -->|"Second half, 1/2 to 1"| H2["L1 → L2, L3 → L4"]
```

Odd and even halves keep each level from acting as both source and target in the same half. All jobs in a half are independent and depend only on the prior root.

### Pacing and lending work to a helper thread

Records advance a cycle's `Progress` from `0` to `65,536`. Without a helper thread, the store does its share of flushing or compaction after each record. It works ahead by a 2× lead (`LEAD = 2`, capped at `config_record_ahead_max` per record), leaving less work for an unexpected checkpoint. A checkpoint record finishes the cycle's remaining compaction synchronously. That cost grows with the cycle: it reached 10–11 seconds in the 24-hour soak at 78 GiB per replica. Callers must account for that cost when choosing checkpoint frequency.

To move flush or compaction work from the apply thread, a caller can lend the current flush or compaction half to a helper thread via `Store.lend` / `Loan.advance` / `Store.take_back` (`Store::start_helper` in Rust). Because each output becomes visible only at its fixed cycle progress (`PROGRESS_FLUSH`, `PROGRESS_HALF`, or cycle end), lending work **never changes a root hash**. If the helper falls behind, `Store.is_waiting` reports when a caller must wait, spreading pauses across the remaining cycle instead of stalling one record at the boundary.

### Proving the backlog stays bounded

**The proof bounds logical compaction work, not elapsed wall-clock time.** A fixed work budget avoids rate-limiter tuning only if each cycle can complete the necessary compaction. If a level repeatedly receives more than the budget lets it remove, its backlog grows without bound.

`engine/plan.blood` selects tables to move down when a level exceeds its limit or its dynamic share of the levels below. Each lower level gives a share, its bytes divided by the growth factor once per level of distance, and the largest counts. So a first small table in a new deepest level does not shrink the levels that already had data below them. The dynamic share prevents deletion markers (tombstones) from accumulating in upper levels:

1. Group adjacent tables until each group (except possibly the last) holds at least half of `config_table_bytes_max`.
2. Repeatedly pick the group with the lowest overlap-to-size ratio in the level below. Break ties by lowest key. Stop when the level meets its goal or the next group would exceed `config_level_work_max`.
3. If the store outgrows its configured capacity, `config_grown_for` raises the effective growth factor to the smallest value that fits the deepest level. It scales intermediate limits and budgets proportionally.

**Why grouping matters.** An early version of `plan.blood` scored individual tables. While proving the bound in Lean 4, we found a counterexample (`a4cd7a3`): many tiny tables in level $k$ can all overlap the same full-sized table in level $k+1$. The planner charged each small table for the entire large table below. This exhausted `config_level_work_max` while removing almost nothing. Grouping small neighbors to at least `table_bytes_max / 2` bounds boundary-sharing overhead across the whole level to at most `2 * level_bytes` (`Budget.groupsFrom_overlap` in `proof/budget.lean`).

`proof/budget.lean` is ~1,000 lines. `gate/run.sh` checks it whenever `plan.blood`, `config.blood`, or the budget rules in `store.blood` change. It proves the following for every configuration accepted by `Config.validate` and any key distribution:

- While a store does not shrink, levels $1 \dots n$ end every cycle within the sum of their limits plus one flush per two levels.
- When a store shrinks after its growth factor has increased, levels stay within a bound derived from the peak growth factor and drain back to their targets.
- **Per-record work bound (`801254e`):** For non-checkpoint records, compaction reads are bounded by the work due with that record, or its allowed work-ahead if larger, plus two entries (`config_record_work_max`). `apply` checks this bound at runtime, including on cycle-ending non-checkpoint records.

Because Lean verifies a mathematical model rather than Blood bytecode, `proof/run.sh` cross-checks the Lean model's limits, goals, due work, and chosen table groups against `engine/plan.blood` and `engine/config.blood` on 12,000 random test cases.

---

## 4. Storage Format, Reads, Filters, and Exports

`xf` writes manifests in format `XFM8` and tables in format `XFT5`. `v0.0.3` to `v0.0.5` write `XFM7` and `XFT4`, `v0.0.2` writes `XFM6` and `XFT4`, and `v0.0.1` writes `XFM5` and `XFT3`. No version opens a store of another format: it fails with `StoreRefused.Corrupt` (internally `BadFormat`). Section 5 explains what `XFM6` changed. `XFM7` has the same layout, but compaction chooses other tables for the same log, so the roots differ. In `XFT4`, a block ends before it grows too large, and not after. `XFT5` has larger filters, and `XFM8` adds one number to the configuration: where the first cycle starts ([DESIGN.md](DESIGN.md#stores-that-take-turns)).

A table (`XFT5`, `engine/table.blood`) is one immutable file:

```mermaid
flowchart LR
    B["Compressed blocks (block 0 .. block n)"]
    subgraph TAIL["Table tail (BLAKE3 hash names the .table file)"]
        IDX["Block index: hash, end, low key per block"]
        BF["Split-block Bloom filter (12.8 bits/key, 32 B blocks)"]
        FT["Footer (12 B)"]
        IDX --- BF
        BF --- FT
    end
    B --- TAIL
```

- **Tail-hashed naming.** The filename is the BLAKE3 hash of the tail (index + filter + footer). Because the index stores the 32-byte BLAKE3 hash of each compressed block, the filename cryptographically commits to every byte of the file. A point read can fetch and verify one block without reading the rest. Unlike a short per-block cyclic redundancy check (CRC), this catches a valid block read from the wrong offset or a stale table.
- **Prefix-compressed blocks with LZ4.** A block ends before the entry that would take it over 16 KiB in memory. Only a single entry larger than that makes a larger block. Keys share prefixes within a block. Prefix encoding restarts every 16 entries (`RESTART_INTERVAL = 16`) to support binary search. The in-engine LZ4 encoder (`engine/compress.blood`) compresses a block when compression saves at least 1/8th. Before dropping the uncompressed bytes, `BlockBuilder` decompresses every block and asserts byte equality (`check_packed`) so a compressor bug traps immediately rather than corrupting durable state. Since `a1855bb`, the encoder writes the same bytes in less time: on 16 KiB blocks like Restate's, it compresses 2.4 times as fast and decompresses 1.45 times as fast on an EPYC CPU.
- **Reads and the S3-FIFO block cache.** Table indexes and Parquet-style split-block Bloom filters (12.8 bits/key, ~0.4% false positive rate) stay in memory. A point lookup reads at most one block from the flush table and one per level. It usually reads none from a table that lacks the key. Scans ask the operating system to read ahead two blocks per level at once (`Scan.expect` lets a caller start several scans together). The fixed-budget S3-FIFO block cache (`engine/cache.blood`) accepts blocks only after hash verification and identifies them by block hash, so it never caches unchecked bytes and cannot return a stale block after a table is rebuilt. Its admission and eviction policy reduces cache pollution from scans.
- **Reads without a snapshot.** `Reader.get` looks up one key from any thread. It copies what the memtables hold under one lock, then uses only cached blocks. A cached block is named by its hash, so it stays correct even if its table is deleted meanwhile. If a block is missing from the cache, or the key has too many versions for one slice, `get` takes a snapshot and starts again. `Reader.get_in_memory` returns `WouldBlock` when a block is missing.
- **Tables shared by count.** Each open table is held as a counted `Shared<Table>` (`engine/held_tables.blood`). A reader takes the store's lock to get a share of a table, then reuses that share for the table's other blocks within a call. A scan gives its shares back at the end of each call, and the next call takes them again.
- **Bottom-only compaction filters.** Compaction drops values rejected by `Operators.keep` only at the bottom level, so an older value from a deeper level can never resurface. Reads apply `keep` too, so compaction timing does not change read results.
- **Exports and imports.** Roots, exports, and new replicas use the same content-addressed representation (`disk/export.blood`). `Store.export` places a non-expiring hold on the published root (at most one active hold per store) and copies only the tables the destination lacks, followed by the manifest. `Store.import` verifies every byte against the trusted root hash; the caller then replays the rest of the log.
- **Format regression tests.** `disk/golden/` holds reference stores and exports for the current format (`XFM8-XFT5`) and for older ones (`XFM3-XFT2` through `XFM7-XFT4`), which must be refused. Any accidental byte change fails `golden_tests.blood` on x86-64 and in weekly ARM64 CI.

### Key design choices and alternatives considered

| Choice in `xf` | Alternative rejected | Why |
|---|---|---|
| Flush at the end of every cycle | Keep the frozen memtable only in memory (as TigerBeetle does) | Writing each byte once more gives a durable root covering every record in the cycle and a single recovery path |
| End cycles by bytes, record count, or checkpoint record | Fixed number of records per cycle | Callers write variable-sized records; a fixed count alone does not bound memory |
| Snapshots pin existing tables (`LocalOptions` bounds) | Keep old versions inside SSTables (as RocksDB does) | Local reader timing would change compaction output and break replica convergence |
| Content-named tables (`<blake3>.table`) | Sequential file numbers | Content hashes support end-to-end verification, O(1) replica comparison, and incremental exports |
| Apply `keep` filter only at the bottom level | Filter at every level | Dropping a value in an upper level could expose an older version underneath |
| Under memory pressure, shrink the cache, expire snapshots, or refuse a record | End a cycle early when all stores together hold too much | Neighboring stores differ between replicas, so equal logs would no longer give equal roots |
| Whole-store manifest file | Append-only manifest changelog | One small file to hash, publish atomically, copy on export, and compare across replicas |

---

## 5. Bounded Memory for Many Stores

A node that runs one store per partition or actor may hold 24 to 100 stores or more. Memory limits set per store then multiply. In the 24-store NVMe runs of `09c47fe` in Section 9, each store had its own block cache. `xf` reached 6.2 GiB of process memory, and RocksDB with a database per partition reached 3.1 GiB.

Since `v0.0.2`, an `Env` gives its stores one set of budgets to share. The host creates one and opens stores in it with `Store.create_in`, `Store.open_in`, or `Store.import_in`. It may also use several, for example to keep bulk metadata apart from replicated partitions. A store opened without one gets a private `Env`. Each store also keeps its own snapshot limits (`LocalOptions`).

**The budgets bound accounted engine memory. They are not a limit on process RSS, and `xf` still allocates after startup.**

| Budget in `EnvConfig` | What it covers | When it runs out |
|---|---|---|
| `memtable_bytes_max` | Active and flushing memtables, in fixed 1 MiB slabs. Each store reserves its share when it opens. | `open` fails with `MemoryFull`. An open store holds its reservation, so `apply` never waits for a slab. With `shared_memtables` (see below), stores reserve nothing, and `apply` can return a retryable `MemoryFull`. |
| `snapshot_slab_bytes_max` | Memtables that only snapshots still need | The oldest snapshots across stores expire with `SnapshotTooOld`. A store without records cannot respond, so those of other stores go in their place. |
| `cache_bytes_max` | One S3-FIFO block cache for all stores, in up to 64 shards | The cache evicts blocks. |
| `scans_max`, `snapshots_max` | Scans and snapshots that readers hold open | The reader gets a retryable `TooBusy`. Each writer has one reserved slot of each kind, so readers cannot starve `apply`. The one-store preset allows 32 scans and 1,024 snapshots. One store holds at most `snapshots_max + scans_max + 2` pins on its state. |
| `oversize_bytes_max` | Flush and compaction buffers larger than 1 MiB | Steps wait in arrival order. A waiting step holds no store lock and no other turn, so steps cannot deadlock. A step larger than the whole budget runs alone. |
| `metadata_bytes_max` | Table indexes, Bloom filters, footers, boundary keys, and table lists | Relief in the order below, then `apply` returns a retryable `MemoryFull`. |

**Memtable reservations.** With `Config.default()`, a store reserves 67 MiB: room for one full memtable, for the first 1/16 of the next cycle, and for a record of maximum size in each. For 24 stores that is 1.57 GiB. This is the most their memtables may take, not what they always hold: stores take slabs as they need them, unless the host sets `prefault`. The number is small because the end of a cycle counts nearly what an entry takes in memory: 26 bytes beyond its key and body. Before format `XFM6` it counted 9, and tiny entries took over three times what was counted. The reservation was then 139 MiB, or 3.3 GiB for 24 stores.

**Shared memtables (`v0.0.3`).** The reservation grows with the largest record. A store that accepts records of 68 MiB, with a memtable limit of 68 MiB, reserves 525 MiB and rarely uses more than a few. With `EnvConfig.shared_memtables`, stores reserve nothing and take slabs from one pool. The option is off by default and changes no stored byte. Before writing a record, a store takes every slab that the whole record could need, or none. If the pool has too few, `apply` returns `MemoryFull`, and no LSN or root changes. The caller must apply the same record again once memory is free, and never skip it. `Store.memtable_bytes` reports how much each store holds. `Store.trim_free_slabs` returns the slabs that a store keeps for its next memtable. A pool smaller than one store's worst case can refuse a record for good; [STATIC_MEMORY.md](STATIC_MEMORY.md#23-memtables-that-stores-share) says how to size it and how to clear a refusal. We have not benchmarked this mode.

This has a cost. Entries count for more, so cycles end sooner, and the store flushes and compacts more often. In Section 9, write amplification rose from 4.28 at `752be7c` to 4.59 at `4b6e164` with one store. The smaller level 1 of `v0.0.3` more than made up for that: it is 3.73 at `a91f37b`. The smaller blocks of `XFT4` contribute too. In the small soak, we measured the two apart by what a checkpoint writes. Shorter cycles caused 37% of the increase there, and smaller blocks 63%: the same tables take 2.8% more bytes in files ([`limits.tsv`](../trial/soak/limits.tsv)).

**Frozen memtables go early.** The flush of a frozen memtable finishes by the first 1/16 of the next cycle, or sooner if a checkpoint ends that cycle early. Snapshots taken since the cycle boundary then move to the flushed table and stop holding the memtable. Scans already open keep it until they close. So does a `Snapshot.get` that needs several locks to read a long key, until it returns. When slabs come back, `Env` keeps only the free ones that the stores' own memtables can still need. It returns the rest to the operating system, so a burst of snapshots does not keep its memory (`e0ee6e1`). With `prefault`, it keeps the slabs of the snapshot budget too.

**The cache is shared by content.** Blocks are keyed by their BLAKE3 hash, so sharing cannot change a read or a root. A lookup holds its shard's lock only to find the block. It parses and searches the block after releasing the lock.

**Slots are counted without a lock.** Each store has a seat in the `Env` with atomic counts of its scans and snapshots, on cache lines of its own (`engine/env_slots.blood`). Each time a store takes a seat, the seat gets a new 46-bit generation number. Numbers are never reused, so a late return from a closed store changes nothing.

**Work buffers and hot keys.** Each store reuses one set of buffers for flushes and compactions. It grows at first use and holds about 5.0 MiB after an ordinary flush with the default configuration. The store trims a buffer that grew past its limit, 1 MiB for most, once the large block or table is done. A key may have tens of thousands of merge operands, so flushes and reads copy its versions in slices of at most 256 KiB and one entry.

### Table metadata grows with the data

The size of indexes and filters depends on the data, so a store cannot reserve it at open. `Env` keeps a running count for each store and relieves pressure in four steps:

1. **Stop admitting stores.** Once open stores use four fifths of the budget, no further store may join them.
2. **Borrow from the cache.** Metadata beyond its budget takes the difference from the shared block cache. The cache gets it back when the metadata shrinks.
3. **Expire snapshots.** Each store expires its own oldest snapshots that keep replaced tables.
4. **Refuse the record.** `apply` returns `MemoryFull` and does not apply the record. Tables held by any store can cause this in every store of the `Env`. Reads continue, and applying the same record later gives the same root.

Retrying alone may not succeed: table metadata has to be freed, or the budget raised. A store frees metadata when it cleans up during `apply`, or during `publish` if a root is waiting. Closing or reclaiming a store frees its part too. Releasing a snapshot is not enough until the store that owns it does one of these. Otherwise the operator must raise `metadata_bytes_max` or `cache_bytes_max` far enough (`Env.resize_metadata`, `Env.resize_cache`).

Metadata pressure never stops a store. The host must set this budget: the preset for a single store leaves it at 64 TiB, because the configuration does not say how much data the store will hold.

### One store's failure stays its own

`Env` records which store holds each reservation, slot, and turn. `Store.close` returns them. After a trap, the host returns them in two steps:

1. **At once,** the thread that trapped calls `Env.release_oversize`. This ends the store's large step, so other stores stop waiting for it. Other threads may still be in calls on the trapped store.
2. **Once every call on that store has ended,** including calls that were waiting, the host calls `Env.reclaim`. This returns the rest, and healthy stores can use that budget.

A trap while a store is being created or opened is different. The host has no store id to reclaim yet, so in a shared `Env` the metadata counted so far and the store's place in the list stay taken until the `Env` goes.

The trapped store's slabs and table indexes are not reused: the process frees them with the last handle, or never if the host lost one. When a slab passes from one store to another, `Env` zeroes the bytes that were written.

### What the budgets leave out

Work buffers, read results, scan batches, new tables not yet handed over, allocator overhead, and fragmentation are outside every budget. Snapshots of a store without records can hold a snapshot budget past its limit until that store's next record. [STATIC_MEMORY.md](STATIC_MEMORY.md#8-uncounted-items-and-known-limits) lists every exclusion and known limit.

### Measured effect

In a run of 24 stores at 24,000 records/s, `xf` at `a91f37b` peaked at **2,838 MiB** of process memory with a shared cache of 768 MiB. RocksDB with a database per partition peaked at 3,233 MiB. At full speed, `xf` at `00b32c7` peaked at **3,149 MiB** with the same cache, and RocksDB at 3,235 MiB. Section 9 has both runs.

Three smaller measurements come from a microbenchmark and the soak harness:

- **Copying a table set:** cloning a set of 75,000 tables took 0.37 ms and 3 allocations, down from 3.8 ms and 150,002 (`trial tableset`, `a9d2fc0`).
- **Reusing compaction buffers:** about 47,000 soak records made 25.7 million allocations, down from 45.6 million (−44%). `trial/soak/compare.sh` measured this for `a04db2d` against the commit before it. All 67,516 roots that it compared matched, including those of its separate small-store cases.
- **Packing table keys:** `e0ee6e1` puts the first and last key of each open table in the same buffer as its index and filter. Each used to have a small allocation of its own, which kept a 16 KiB allocator slab from being reused. At the end of the small soak, those slabs held 720 KiB, down from 15,776 KiB.

---

## 6. Crash Consistency, `fsync` Failures, and Verification

### The storage contract (`docs/FAULTS.md`)

On Linux (ext4 and XFS), the kernel can mark dirty pages clean after a failed `fsync` (Rebello et al., USENIX ATC 2020). A second `fsync` can return `0` without writing the lost data. After a process restart, the unsynced manifest can still be visible in the page cache. The process may then mistake it for durable data.

The ten store rules in `docs/FAULTS.md` address these failures. Five points matter here:

1. **Strict publish order (Rule 1):** Write table pieces to `new` and `fsync` it once → rename `new` to `<hash>.table` → `fsync(dir)` → write `manifest.new` and `fsync` → rename to `manifest` → `fsync(dir)` → only then advance `lsn_durable` and begin deleting old tables.
2. **Never retry a failed or interrupted `fsync` (Rule 2):** Every file mutation requires a non-copyable `DiskPermit` (`0a0b9a8`). `gate/rules.blood` forbids creating one outside `disk/directory.blood` and `disk/turn.blood`. In a multi-threaded store, `take_turn` acquires `DiskLock`, checks `state.failure`, and lends a permit only if the store has not failed. A fatal I/O error sets `state.failure` and stops further file mutations by both writer and helper. Failed deletes are an exception: they leave a file for later cleanup. Blood's `std.os.sync` retries `EINTR` internally, so `disk/sync_once.blood` calls Linux `fsync` directly and stops the store on `EINTR`.
3. **Never trust a visible manifest or leftover table on open (Rules 3 & 4):** `Store.open` validates the manifest against the caller's `LogRange` (`trimmed..=highest`) and checks every table's tail. It rewrites and re-syncs the manifest before deleting leftovers. Writes never reuse an existing table file.
4. **Delete replaced tables without blocking (Rule 1):** Publishing a root queues the tables that it replaced. Each later record deletes one file. Since `v0.0.3`, a `publish` call with no new root to publish deletes the rest of the queue, so a store that goes idle does not keep it. Both take the disk turn through one atomic step, `DiskLock.try_hold`. If another thread is changing files, they leave the rest for a later call. A table that a snapshot held when the root was published is not queued; it waits for the next root.
5. **Recover from a full disk (Rule 10):** A pre-allocated, zero-filled `reserve` file matches the manifest size. On a 100%-full disk, the store deletes `reserve`, republishes the manifest into that space, deletes leftovers, and recreates `reserve`. This works only if the freed space stays free. If the process dies while `reserve` is deleted and another program on the same file system fills the disk, the store does not open until there is room again. No data is lost. A file system that never writes in place may also need space to delete a file ([FAULTS.md](FAULTS.md#known-gaps)).

### Six verification methods

The six methods check different failure modes:

| Tier | Mechanism | What it covers |
|---|---|---|
| 1. Compile-time + static gate | Blood effects (`caps: []`), `linear` types & `DiskPermit` scoping (`0a0b9a8`), `enum Phase`, `const` asserts, acyclic module dependencies (`gate/layers.tsv`) | Restrictions on engine effects, unreleased linear resources, permit access, illegal phase transitions, and cyclic dependencies |
| 2. Deductive proof | Lean 4 (`proof/budget.lean`) + 12,000-case conformance | Model: compaction backlog stability and the per-record work bound (`config_record_work_max`) for all valid configurations. Implementation: agreement on the tested cases. |
| 3. Bounded models + conformance | `pkg/verify` (`publish_order`, `export_order`, `log_contract`, `root_lifecycle`, `adoption`) + code replay | Protocol state machines (223–11,111 states) and agreement between code and model within the checked bounds |
| 4. Deterministic simulation | Seeded single-thread turn scheduler with a different mix of work per seed (`Turns.Lock`, `Turns.Disk`, `Nemesis` with `fsync` amnesia, too many open files (`EMFILE`), a read-only filesystem (`EROFS`), interrupted calls (`EINTR`), short reads/writes, random `readdir` order, zeroed/swapped/truncated files, and hung syncs) + bounded exhaustive `every_order_tests` | 60,000+ multi-thread fault/crash/export seeds; linearizable reader histories; in-memory reads during hung `fsync` |
| 5. Mutation, fuzzing + runtime budgets | `gate/mutate.sh` plants 1,931 mutants across all 51 production files of `engine/` and `disk/` (`gate/mutants.blood`); 39 planted fault patches (`trial/planted/`, `trial/soak/planted/`); coverage fuzzers (`trial/fuzz.sh`); hot-path `@budget` allocation/copy/step traps (`92061b3`); 40,000 C-boundary seeds under AddressSanitizer (ASan) and UndefinedBehaviorSanitizer (UBSan) (`trial/boundary.sh`); safe Rust model test (`rust/tests/model.rs`) | Test-suite gaps, untrusted input decoding, hot-path regressions, FFI safety |
| 6. Real Linux filesystems | LazyFS kills (180 process lifetimes, 842 exports); `dm-log-writes` replay at each flush and with torn sectors on stores and imports (`9e75691`) across ext4/XFS/Btrfs; `dm-flakey` failed syncs (270 failures across ext4/XFS/Btrfs); multi-day two-replica soak (`trial/soak/`) | Kernel page-cache, journal, and I/O-error (`EIO`) behavior |

### Real bugs caught along the way (`gate/bugs.tsv`)

`gate/bugs.tsv` links every bug found after its commit to a permanent regression test. It has 45 entries. Selected examples:

| Found by | Bug | Root cause |
|---|---|---|
| Fault sweep (`707a1c7`) | Failed `create` could lose the whole store on a later power loss | `create` reused a directory whose own name had never reached disk after a failed parent sync |
| Lean proof (`a4cd7a3`) | Compaction budget exhausted while level grew without bound | The planner scored small tables separately, charging each for the same large table below |
| Fuzzing (`a1b181d`) | The decoder silently accepted a delete write with a non-empty body | `batch_of` dropped the body instead of rejecting malformed input |
| Review (`9ded860`) | 16 distinct compressed blocks decoded identically | LZ4 decompressor ignored match-length nibble in final token |
| Review (`b99cfcf`) | `apply` stalled up to 0.7 s on 60,000-operand key | `ReadState.find` / `chunk` ran user merge operators while holding the global read/write mutex |
| Review (`8a7b167`) | The helper never published a checkpoint when the log went quiet | Rust `Store::apply_encoded` handed work to the helper *before* `apply`, never *after* |
| Review (`9c2f72b`) | `TransactionScan::current()` panicked or read wrong batch after error | Cached byte offset into `Scan::lent` survived a failed refill |
| Fault tests (`d94eb1c`, `e4b8183`) | `apply` still touched disk even when a helper thread kept up | Flush completion started compaction on the writer thread, and the first record after publish listed the directory |

### Fault tests added in `v0.0.2` (`be1c325`)

- **Swarm simulation.** The seed decides what kinds of work a run does. Two of three seeds turn off two of five kinds: checkpoints, publishes, exports, snapshots, or reads. About half of those also put every write on one key. The third keeps the full mix. The simulators of separate stores and of stores that share an `Env` both do this.
- **Repeated failures during recovery (Rule 10).** On a disk without free space, five attempts to open a store fail in a row. Each hits an injected fault, then a restart or a power loss. After each, the reserve is whole or absent, and the reserve and the free space together are never larger than one manifest. The next open succeeds, has a whole reserve, and replays the log to the expected roots.
- **Damage found by compaction.** One bit flips in a table that a lent compaction job reads. That store stops with `BadHash` and stays stopped. Another store in the same `Env` goes on to its expected root.
- **Faults from the real operating system.** `rust/tests/os_faults.rs` covers a read-only directory, running out of file descriptors (`EMFILE`), and handles that outlive their store. By hand, `trial/pause-fsync.sh` holds one store's `fsync` for two seconds and checks that a second store in the same `Env` keeps publishing and that reads from memory continue.

### Testing the tests

We test the suites by planting bugs. Thirty-nine planted fault patches in `trial/planted/` and `trial/soak/planted/` are verified to apply cleanly on every commit. `faulty_disk_tests` catches 24 of 24 storage-rule mutants. `dm-log-writes` catches 4 of 5 missing-sync mutants on all three filesystems. The Rule 2 simulator catches all 3 unlocked-step mutants within 215 seeds.

---

## 7. Automated Gates, Review, and Prior Art

`xf` draws on TigerBeetle's deterministic LSM compaction and TigerStyle, and FoundationDB's single-thread deterministic simulation. Jepsen informs the fault injection; Aeron informs the hardware-aware design and allocation discipline. The store also draws on Rebello et al.'s `fsync`-failure rules, S3-FIFO caching, and Parquet split-block Bloom filters. Ousterhout's principles guide the design. [CREDITS.md](../CREDITS.md) records these sources.

Coding agents write most of the day-to-day code. We are testing whether independent review and automated checks that reject weakened rules can maintain engineering standards as that code changes.

### Checking code and commit rules

After hook installation, Git runs [`gate/run.sh`](../gate/README.md) before every commit and push. It runs quick checks before a commit, and everything before a push. The gate checks code structure, module dependencies, links, C API doc sync, assertion density, public API size, recursion, Rust formatting, Clippy, strict `rustdoc`, fast `trial/soak` unit tests, planted-patch applicability, and commit messages. `gate/gate_tests.blood` checks that the gate rejects violations. Maintainers run mutation testing (`gate/mutate.sh`) and the 16-minute small soak (`trial/soak/small.sh`) by hand. The soak checks its own results and must pass before each release.

**The full gate takes about a minute and a half on a 16-core machine.** It took about 8.5 minutes before `f855d2d`. It splits the Blood test files into seven shards that run at the same time. Four hold the slowest files and run as release builds. The other three run as development builds, and hold every test with a `@budget`. The gate compares the number of tests that ran with the list from `blood test --list .`, so a shard cannot drop a test unnoticed. It finds the Rust test targets through `cargo metadata` and runs them in parallel too. For work in progress, `gate/run.sh fast` runs a subset in about a minute.

The list of exceptions to the source rules, `gate/exceptions.tsv`, is empty. The table shows the main checks:

| Check | Where it lives | What it blocks |
|---|---|---|
| Acyclic module dependencies | `gate/layers.tsv`, `gate/layers.blood` | Upward or cyclic imports across the 21 layers of `engine/`, `disk/`, and `embed/`, plus source files missing from their package's `README.md` |
| Public API size and file length | `gate/surface.tsv` | Exceeding the cap on total public items or longest non-test file; raising a cap needs a `Checks:` line, and maintainers lower caps by hand when they simplify code |
| Assertion density | `gate/density.tsv` | Letting the density of assertions active in release builds fall below the floor per 100 non-trivial functions (`engine` ≥ 51, `disk` ≥ 41, `embed` ≥ 9) or packing multiple conditions into one `assert` |
| Allocation & step budgets | `gate/allocating.tsv`, `@budget` | Introducing a new allocating function in `engine/` or breaking zero-allocation / zero-copy / step budgets on hot-path functions |
| Structural & safety rules | `gate/rules.blood`, `gate/run.sh` | Functions over 70 executable lines (tests included), recursion of any cycle length (`blood show --callers`), unchecked narrowing casts, missing visibility declarations, or creating a `DiskPermit` outside `disk/directory.blood` and `disk/turn.blood` |
| Dead code and work under shared locks | `gate/ratchets.blood`, `gate/api.tsv` | Code that only tests use, `pub` items that only their own package uses, and allocation, parsing, or decompression under a lock that stores share in an `Env` |
| Anti-weakening commit check | `gate/commit.blood` | Removing or relaxing an assertion, lowering a test count/threshold, or adding a mutation survivor without an explicit `Checks:` explanation in the commit message |
| Bug ledger & mutation pins | `gate/bugs.tsv`, `gate/survivors.tsv` | Losing a regression test for a historical bug (45 entries) or letting a documented mutation that tests did not catch drift from its source line |
| Accelerated soak & allocation ratchet | `trial/soak/limits.tsv`, `trial/soak/small.sh`, `trial/soak/planted.sh` | Memory growth, orphan files, file-descriptor leaks, or checkpoint write regressions across 17 hours' worth of cycles. The run takes 19 minutes, 3 of them on many small stores. Planted faults check that the soak detects these problems. Maintainers run the soak before each release. |

### Independent review and limits

Reviewers using models that did not write the code challenge architecture changes, FFI boundaries, and simplifications. Humans oversee the design. Review findings can lead to new tests or stricter gate rules.

The gates check only specified rules. Lean proves properties of a mathematical model; conformance tests compare selected cases with the implementation. Fast simulations still need checks against real Linux filesystems and external workloads. Humans must judge what to delete. Section 10 lists how to check the claims; Section 9 reports the measurements.

---

## 8. Embedding Beyond Blood

`embed/` exposes a C application binary interface (ABI) over boxed Blood handles (`std.hot`). Operators use in-place buffers; reads lend memory without copying through `xf_host_lend`. The boundary catches Blood traps (`XF_TRAPPED`) and host operator panics without unwinding across C. A trapped handle stays unusable and allocated until process exit. In a shared `Env`, the host can still reclaim what that store reserved (Section 5). The Rust binding (`rust/`) wraps the ABI in borrow-checked `Snapshot` and `Scan` handles that lend slices directly from Blood's memory. It also supports an optional helper thread.

`Reader` in Rust serves point reads from any thread. A reader and its clones share a lock-free pool of up to 64 handles with per-clone slot affinity, so that many reads run in parallel without mutex contention (falling back to the base mutex only for `snapshot()` or when all 64 slots are busy). A `get` whose answer is in memory usually takes no snapshot slot. The exception is a key whose versions in a memtable span more than one slice: more than 4,096 versions, or more than 256 KiB across several versions. That read needs a snapshot even in memory, so it can fail with `TooBusy` or `SnapshotTooOld`. In `trial cost` at `2ff750b`, a read without a snapshot takes 614 ns from a cached block and 355 ns from the memtable. With a snapshot for each call, these reads take 827 and 533 ns. `Scan::peek` lends the next pair without advancing, and `Store::read_config` reads and verifies a store's manifest configuration without locking or opening the directory (so hosts can size `EnvConfig::for_store` before `Store::open_in`).

[C_API.md](C_API.md) documents handles, wire formats, lifetime rules, and measured FFI overhead (`+8` to `+25` ns on reads).

---

## 9. Evaluation

We replay a recorded log-backed workload modeled on [Restate](https://restate.dev)'s partition store (`compare/`). Restate is a reference workload; this comparison implies neither adoption nor endorsement. Each log record is ~900 bytes. The store retains 200,000 completed requests (~10 KiB each, ~1.1–1.2 GiB compressed). The workload mixes point lookups, range scans, merge operators, and transactions that read their own writes.

There are three sets of runs, on different machines and disks. **Do not compare figures across them.** The newest set measures `dc4a3a9` (`XFM8`/`XFT5`, Blood `0.0.30`) on [AWS Graviton5 local NVMe (`m9gd.2xlarge`)](#aws-graviton5-local-nvme-dc4a3a9-and-aed53f6), alongside a four-engine `kv-bench` comparison (`aed53f6`). Two historical x86-64 sets remain for reference: [`a91f37b`](#v003-on-a-faster-ebs-volume-a91f37b) and [`4b6e164` / `00b32c7`](#v002-on-the-same-volume-4b6e164-and-00b32c7) on a faster EBS volume, and `09c47fe` on `i7i.4xlarge` NVMe and EBS.

### AWS Graviton5 local NVMe (`dc4a3a9` and `aed53f6`)

*Measured* on 2027-01-01 on an AWS `m9gd.2xlarge` (8-core ARM Neoverse-V3, 7 vCPUs usable under agent cgroup, 32 GiB RAM / 28 GiB usable, 474 GB local NVMe SSD, `ext4`), compiled by Blood `0.0.30` and Clang `18.1.3`. Every pair verified identical read and content digests ([compare/FINDINGS.md](../compare/FINDINGS.md#007-on-aws-graviton5-nvme-m9gd2xlarge)).

**Partition replay (`compare/`, `dc4a3a9` vs. RocksDB `11.14.0`, single runs):**

| Metric | 1 Store `xf` (2M rec) | 1 Store RocksDB | 24 Stores `xf` (100k ret., 13 GiB*) | 24 Stores RocksDB split |
|---|---:|---:|---:|---:|
| Throughput (rec/s) | **44,860** | 30,093 | 24,000 *(paced)* | 23,999 *(paced)* |
| Latency p99 / p99.9 / max (ms) | **0.39** / 0.87 / 3.10 *(tx)* | 0.44 / **0.69 / 2.42** *(tx)* | 0.48 / **1.87 / 16.8** *(wait)* | **0.41** / 2.03 / 25.4 *(wait)* |
| CPU seconds, fill / after fill | **73.5 / 64.5** | 110.0 / 122.6 | **907 / 226** | 995 / 290 |
| Settled write amplification | **3.72×** | 5.45× | **3.41×** | 4.33× |
| Disk reads after fill (MiB) | **1,510** | 8,430 | 4,020 | **3,256** |
| Peak process RSS (MiB) | **185** | 235 | **2,640** | 3,062 |
| Fill time / post-run settle (s) | 55.5 / **0.0** | **53.3** / 10.5 | 222 / **0.0** | **198** / 19.4 |

*\*The 24-store ARM run halves `retained` from 200k to 100k and cuts the cgroup cap from 24 GiB to 13 GiB so files still exceed page cache; do not compare directly with the 200k-retained 24-store rows below.* On a paced single store (`4,000` rec/s, `batch=32`), `xf` reaches **0.28 / 0.46 / 3.26 ms** arrival-to-commit latency versus RocksDB's **0.39 / 0.51 / 1.49 ms**, with 15.0 vs. 21.3 CPU seconds after fill.

**Deterministic cycle staggering (`stagger=0`, 24 stores at 24k rec/s, A-B-B-A order):** Without staggering, all 24 partitions flush in lockstep every ~29 s, hitting **1,228 / 1,412 MB/s** peak write seconds and **4.72 / 2.36 ms** p99 (**27.8 / 23.1 ms** p99.9, **133 / 111 ms** max). Creating each store with `Config::default().staggered(i, 24)` (via a local `compare/` harness patch `XF_STAGGER_OF=24`) cuts p99 to **0.48 / 0.39 ms** (6–10× lower paired), p99.9 to **1.93 / 1.02 ms** (14–23× lower paired), worst wait to **22.1 / 22.8 ms**, and peak write seconds to **131 / 136 MB/s** (~10× flatter) with similar fill time (~215–225 s) and peak RSS (~2,540 MiB).

**Four-engine microbenchmark (`kv-bench --scale full`, `aed53f6`, median of 3 interleaved runs, 4 KiB blocks, 14/14 matching phase digests):** Against RocksDB `11.8.1` (Rust crate `rocksdb` `0.25.0`), fjall `3.1.13`, and LMDB (`heed` `0.23.1`) on the same `m9gd.2xlarge` NVMe:
- **Reads & scans:** `xf` is the fastest LSM tree on `cached-get/1T` (**921k/s**, +36% vs. RocksDB `678k`, +23% vs. fjall `751k`), `cached-get/8T` (**6.48M/s**, +23% vs. RocksDB `5.26M`, +56% vs. fjall `4.16M`), `memtable-get/1T` (**1.52M/s**, 0.82 µs p99), and `scan-full` (**9.75M pairs/s**, +23% vs. RocksDB `7.95M`, +88% vs. fjall `5.18M`), with the smallest disk footprint (16.3 vs. 20.3–48.8 MiB). On `missing-get/8T`, `xf` reaches **12.75M/s** (+27% vs. LMDB `10.06M`, 2.0× fjall `6.23M`; RocksDB `16.00M`) with the **lowest p99 of all four engines (0.55 µs)**, fewest disk reads (45.6 vs. 54.9–312 MiB), and lowest peak RSS (59.2 MiB). On `cold-get/8T` (316k vs. RocksDB 329k/s), `xf` again holds the lowest peak RSS (59.3 vs. 74.4–321 MiB).
- **Writes & trade-offs:** On `insert-random` (317k vs. RocksDB 820k/s) and `insert-sequential` (727k vs. 1.95M/s), `xf` trails because `kv-bench` triggers explicit early checkpoints every 10,000 batches—which compact synchronously in `xf` (p50 checkpoint: 96.1 ms random, 75.0 ms sequential, 94.0 ms mixed) to guarantee deterministic roots—and `xf` has no L0 tier. Throughput includes checkpoints while insert batch latencies exclude them (batch p50 is lowest in `xf`: 9.18 µs random, 2.74 µs sequential). On `mixed-open-loop` (40k reads/s + 64k writes/s), `xf` holds the lowest peak RSS (92.0 vs. 101–195 MiB) and 19.5 µs read p99 (vs. fjall's 18.2 ms), while forced checkpoints push write p99 to 69.1 ms. LMDB runs with `NO_SYNC` + `WRITE_MAP` over the OS page cache (321 MiB RSS on cold-get/8T, 325 MiB on missing-get/8T).

### Historical x86-64 cohorts (`09c47fe`, `a91f37b`, `4b6e164`, `00b32c7`)

The single-store and 24-store tables for `09c47fe` compare `xf` with a helper thread against RocksDB `11.14.0`. RocksDB uses LZ4 on upper levels and Zstd on the bottom level. Both engines run on the same AWS `i7i.4xlarge`, using ext4 on local NVMe and on gp3 EBS provisioned for 16,000 IOPS and 500 MiB/s (both disks active at the same time). The cgroup memory limit is 1 GiB total for one store and 24 GiB total for 24 stores; it includes process memory and Linux page cache. Every figure of this set comes from a single run ([compare/FINDINGS.md](../compare/FINDINGS.md), [compare/waits.tsv](../compare/waits.tsv)). In every pair of runs, both engines return identical reads and finish with identical contents.

Blood `0.0.22` compiled `xf` for the runs of `09c47fe`. Releases `0.0.1` and `0.0.2` pin Blood `0.0.23`, which takes 1.9% more instructions per record and ran 3.5% slower on an in-memory store ([TOOLCHAIN.md](TOOLCHAIN.md#blessed-tools)). Releases `v0.0.3` to `v0.0.6` pin `0.0.28`, and `v0.0.7` pins `0.0.30`; we have not repeated any run of this historical x86-64 section with them. All releases also store the memtable in 1 MiB slabs, unlike the measured engine, using less memory and time per write ([DESIGN.md](DESIGN.md#concurrent-readers)). Their scans request the next two blocks of every level at once ([compare/FINDINGS.md](../compare/FINDINGS.md#scans-from-disk)). The runs also predate `Env` (Section 5): every store had its own cache.

### Single store: settled throughput and resource cost (`09c47fe`, 8,000,000 records, 2 records/tx)

| Metric | NVMe (`xf`) | NVMe (RocksDB) | EBS (`xf`) | EBS (RocksDB) |
|---|---:|---:|---:|---:|
| Throughput, all 8M records (rec/s) | **20,000** | 18,200 | **11,300** | 9,100 |
| Throughput, incompressible values (rec/s) | **15,400** | 13,700 | **6,100** | 5,100 |
| CPU time after fill, all threads (s) | **492** | 714 | **533** | 771 |
| Write amplification (bytes written / received) | **4.3×** | 5.8× | **4.3×** | 6.4× |
| Disk reads (GiB) | **14** | 43 | **14** | 41 |
| Disk space used by files, average / peak (GiB) | **1.1 / 1.2** | 1.3 / 1.7 | **1.1 / 1.2** | 1.1 / 1.6 |
| Peak process resident set size (RSS, MiB) | 307 | **282** | 308 | **264** |
| Initial store fill time (s) | 122 | **66** | 174 | **71** |

On NVMe, `xf` spends 166 s on scans versus RocksDB's 209 s, and 71 s on gets versus 137 s. Commits take 141 s versus 60 s because `apply` paces to its helper thread instead of building compaction debt. After fill, `xf` uses 31% less CPU and reads a third as much from disk on both NVMe and EBS.

### Single store: arrival-to-commit latency (`09c47fe`, p99 / p99.9 / max, ms)

| Open-loop arrival rate (independent of completion) | NVMe (`xf`) | NVMe (RocksDB) | EBS (`xf`) | EBS (RocksDB) |
|---|---:|---:|---:|---:|
| 1,000 rec/s | 0.7 / 1.4 / 3.8 | **0.7 / 1.1 / 1.9** | **1.9** / 4.7 / 20 | 2.0 / **3.5 / 13** |
| 1,000 rec/s, incompressible values | 1.1 / 1.9 / 4.5 | **0.9 / 1.5 / 3.4** | 4.8 / 12 / 39 | **2.6 / 5.8 / 30** |
| 4,000 rec/s | **0.9 / 2.0** / 14 | 1.2 / 2.2 / **6.3** | **5.4** / 134 / 164 | 36 / **64 / 84** |

At full speed over 4,000,000 transactions (2 records/tx), the slowest transaction took **6.9 ms** in `xf` versus **3.1 ms** in RocksDB on NVMe. On EBS, the maxima were **18 ms** and **19 ms** (filling the store before that run took up to 33.8 ms in `xf` on EBS, and up to 45 ms in the run with incompressible values). At 4,000 rec/s on EBS, all ten slowest `xf` transactions occurred in the first second after fill, while the disk was still busy. RocksDB's waits occurred throughout the run; its p99 was 36 ms versus `xf`'s 5.4 ms.

### Multi-store contention: 24 partitions on 16 CPUs, 24 GiB RAM (`09c47fe`, staggered)

To model a node with multiple shards, 24 stores start at staggered times and share 16 CPUs and 24 GiB of RAM, including Linux page cache. Full-speed runs use 2 records/tx; paced runs use 32 records/tx ([compare/FINDINGS.md](../compare/FINDINGS.md#many-partitions)):

| Metric | `xf` | RocksDB (shared DB) | RocksDB (split DBs) |
|---|---:|---:|---:|
| NVMe throughput, 48M rec (k rec/s, raw / with deferred compaction) | **206 / 206** | 59 / 53 | 196 / 164 |
| EBS throughput, 24M rec (k rec/s, raw / with deferred compaction) | 91 / 91 | 57 / 48 | **164 / 136** |
| NVMe fill time (s) / CPU after fill (s) | 292 / **3,670** | 696 / 5,760 | **285** / 3,780 |
| NVMe peak process memory (GiB) / files at end (GiB) | 6.2 / 26 | **2.9 / 19** | 3.1 / 20 |
| NVMe latency @ 96k rec/s total (p99 / p99.9 / max, ms) | **0.6 / 1.5 / 11** | falls behind by 5 s | 4.6 / 10 / 35 |
| NVMe latency @ 24k rec/s total (p99 / p99.9 / max, ms) | 0.5 / 0.7 / 3.8 | 0.5 / 1.4 / 7.8 | **0.4 / 0.5 / 1.8** |
| EBS latency @ 24k rec/s total (p99 / p99.9 / max, ms) | 1.1 / 2.1 / 15 | 0.5 / 1.3 / 7.3 | **0.4 / 0.5 / 8.1** |

- **NVMe:** Including deferred compaction, `xf` processes 206k rec/s versus 164k for split RocksDB and 53k for shared RocksDB. At 96k rec/s, its p99 / p99.9 / max latency is **0.6 / 1.5 / 11 ms**, versus **4.6 / 10 / 35 ms** for split RocksDB. Shared RocksDB serializes batches containing merge operands through one writer queue and falls 5 seconds behind.
- **EBS (91k vs. 164k raw / 136k with deferred compaction):** `xf` saturates the EBS volume (93% disk busy). Two factors account for this. Under the 24 GiB total memory limit, process memory and Linux page cache compete for space. `xf`'s process RSS peaks at 6.0 GiB versus 3.2 GiB for split RocksDB, and its LZ4-only files occupy 26 GiB versus 19.5 GiB for RocksDB with bottom-level Zstd. This leaves less page-cache space for `xf`'s files, spilling more reads onto gp3 EBS. Also, over 1M records per partition, RocksDB still defers deeper compaction: its write amplification is 3.3× versus `xf`'s steady-state 4.2×.
- **Lockstep cycles:** When all 24 stores run in lockstep, their cycles end together. On EBS, this raises `xf` p99.9 to 88–134 ms (`55f17e2`).

### `v0.0.3` on a faster EBS volume (`a91f37b`)

`v0.0.3` halves the default limit of level 1, from 128 to 64 MiB. In an experiment with one store, 2.78 of the 4.53 bytes written per byte received went to level 1: each cycle rewrote nearly all of it to merge a flush of about 14 MiB. The smaller limit reduced write amplification to 3.68×, without a format change. We chose it before a stronger codec for the deepest level. On this workload, RocksDB's codec and block size explain only about 62 of the 293 MiB by which `xf`'s files are larger ([findings](../compare/FINDINGS.md#why-level-1-became-smaller)).

The runs of `a91f37b` use the machine, volume, and settings of the `v0.0.2` runs in the next section. Each `a91f37b` figure is from one run. RocksDB did not run again; its figures are the same as in that section. The gains over `4b6e164` come from every change since that commit, including a faster scan (`2ff750b`), and not only from the smaller level 1.

Settled write amplification also counts the deferred compaction that a store finishes after the last record. For RocksDB with 24 stores, it is 5.81×, versus 5.21× while records arrive. `xf` defers none.

**One store, 1 GiB of memory, 2 records/tx.** The 400,000-record columns for `4b6e164` and RocksDB show medians of three runs:

| Metric | 400k: `4b6e164` | 400k: `a91f37b` | 400k: RocksDB | 2M: `4b6e164` | 2M: `a91f37b` | 2M: RocksDB |
|---|---:|---:|---:|---:|---:|---:|
| Throughput (rec/s) | 26,364 | **33,436** | 16,842 | 25,353 | **33,601** | 14,119 |
| CPU time after fill, all threads (s) | 12.1 | **10.4** | 20.0 | 64.5 | **54.0** | 105.5 |
| Disk reads after fill (MiB) | 347 | **243** | 1,635 | 1,640 | **1,451** | 9,655 |
| Settled write amplification | 4.59× | **3.73×** | 5.58× | 4.56× | **3.70×** | 6.33× |
| Files at end (MiB) | 1,009 | 1,029 | **788** | 1,110 | 1,077 | **785** |
| Peak process RSS (MiB) | **181** | 183 | 265 | 185 | **181** | 266 |
| Transaction p99.9 (ms) | 2.88 | **1.90** | 3.41 | 4.59 | **1.70** | 2.82 |
| Initial store fill time (s) | 83 | 66 | **48** | 83 | 66 | **50** |

`xf` processes 27% more records/s than at `4b6e164` in the short run and 33% more in the long one. Other programs used 2.7 cores during the long run of `4b6e164` and 0.07 during that of `a91f37b`, so part of the 33% may be noise. In the long run, the slowest transaction still takes longer than in RocksDB: 11.1 ms versus 7.7 ms.

At 4,000 rec/s, arrival-to-commit latency (p99 / p99.9 / max) is **0.79 / 1.31 / 2.94 ms**, versus 1.15 / 2.36 / 5.89 ms at `4b6e164` and 2.23 / 51.38 / 62.01 ms in RocksDB.

**24 stores at 24,000 rec/s in total, 24 GiB of memory, staggered.** One run each. The `xf` stores share a 768 MiB cache:

| Metric | `4b6e164` | `a91f37b` | RocksDB (split DBs) |
|---|---:|---:|---:|
| Fill time (s) | 605 | 499 | **305** |
| CPU time, fill / after fill (s) | 1,990 / 197 | **1,729 / 188** | 1,784 / 266 |
| Settled write amplification | 4.62× | **3.73×** | 5.81× |
| Disk reads after fill (MiB) | 2,508 | 6,643 | **529** |
| Files at end (MiB) | 24,565 | 23,807 | **19,323** |
| Peak process RSS (MiB) | 2,876 | **2,838** | 3,233 |
| Arrival-to-commit latency (p99 / p99.9 / max, ms) | 0.77 / 1.28 / 10.72 | 1.18 / 1.93 / 8.49 | **0.28 / 0.37 / 6.60** |

**This is a trade-off.** `xf` fills the stores 17% faster and writes 19% less per byte received. But it reads 2.6 times as much after filling, and p99 rises by 53%. We do not know why it reads more. One hypothesis is compaction: with a smaller level 1, data reaches level 3 sooner. In the one-store experiment, tables first moved into level 3 in cycle 51 instead of 104, and compaction first read existing level 3 tables in cycle 59 instead of 119. After filling, compaction into levels 2 and 3 took in 31% more logical bytes. The other hypothesis is pressure on Linux's page cache, which depends on what else the machine runs. We did not record free memory for `4b6e164`. To settle the cause, both commits must run in turn on an idle machine, with equal free memory at the start.

**Not measured yet at `a91f37b`:** 24 stores at full speed, `shared_memtables`, and everything on NVMe. Other programs disturbed both attempts at the full-speed run, so we do not report them. The [findings](../compare/FINDINGS.md#003-with-a-smaller-level-1) have the details.

### `v0.0.2` on the same volume (`4b6e164` and `00b32c7`)

These runs measure two commits shortly before `v0.0.2`, with `Env`, the 67 MiB reservation, and the faster codec and reads. Level 1 still had a limit of 128 MiB. The runs at full speed with 24 stores measure `00b32c7`, and the others `4b6e164`. Neither commit has the memory changes of `e0ee6e1` (Section 5). All ran on another machine: an AMD EPYC 9R45 with 16 cores and 61 GiB of RAM. Its gp3 EBS volume is reportedly configured for 600 MiB/s, and wrote 667 MiB/s and read 601 MiB/s in a test. Blood `0.0.23` compiled `xf`. RocksDB is again `11.14.0`. The [findings](../compare/FINDINGS.md#002-on-a-faster-ebs-volume) have the details.

**One store, 1 GiB of memory, 2 records/tx.** The 400,000-record columns show the median of three runs, except for `752be7c`. That is the commit before the changes, and it ran once. The 2,000,000-record columns show one run each:

| Metric | 400k: `752be7c` | 400k: `4b6e164` | 400k: RocksDB | 2M: `4b6e164` | 2M: RocksDB |
|---|---:|---:|---:|---:|---:|
| Throughput (rec/s) | 19,948 | **26,364** | 16,842 | **25,353** | 14,119 |
| CPU time after fill, all threads (s) | 14.2 | **12.1** | 20.0 | **64.5** | 105.5 |
| Disk reads after fill (MiB) | **312** | 347 | 1,635 | **1,640** | 9,655 |
| Write amplification | **4.28×** | 4.59× | 5.58× | **4.56×** | 6.33× |
| Peak process RSS (MiB) | **180** | 181 | 265 | **185** | 266 |
| Transaction p99.9 (ms) | 6.82 | **2.88** | 3.41 | 4.59 | **2.82** |
| Initial store fill time (s) | 124 | 83 | **48** | 83 | **50** |

`xf` processes 32% more records/s than at `752be7c`, with the same machine, disk, and settings. Compared with RocksDB, it processes 57% more in the short run and 80% more in the long one. RocksDB's result in the short run depends on how much of its compaction falls inside the run: its three runs ranged from 14,983 to 19,748 rec/s. In the long run, RocksDB has the lower p99.9, and its slowest transaction took 7.7 ms versus 20.9 ms.

**One store, arrival-to-commit latency (p99 / p99.9 / max, ms).** One run each, up to 32 records/tx:

| Arrival rate | `xf` | RocksDB |
|---|---:|---:|
| 1,000 rec/s | **0.95 / 1.97 / 3.18** | 1.28 / 2.00 / 5.51 |
| 4,000 rec/s | **1.15 / 2.36 / 5.89** | 2.23 / 51.38 / 62.01 |

**24 stores at 24,000 rec/s in total, 24 GiB of memory, staggered.** One run each. The `xf` stores share one `Env` with a 768 MiB cache. RocksDB has a database per partition, and 2,048 MiB for cache and memtables together:

| Metric | `xf` | RocksDB (split DBs) |
|---|---:|---:|
| Peak process RSS (MiB) | **2,876** | 3,233 |
| CPU time after fill, all threads (s) | **197** | 266 |
| Settled write amplification | **4.62×** | 5.81× |
| Arrival-to-commit latency (p99 / p99.9 / max, ms) | 0.77 / 1.28 / 10.72 | **0.28 / 0.37 / 6.60** |
| Files at end (MiB) | 24,565 | **19,323** |
| Fill time (s) | 605 | **305** |

`xf` takes less memory than split RocksDB here, and 26% less CPU time after filling. Including the fill, it takes 7% more CPU time: 2,187.5 s versus 2,050.8 s. RocksDB still has shorter waits, smaller files, and a faster fill. At `09c47fe`, the same workload took 5,880 MiB on the older machine. Part of that change is the smaller cache. On the newer machine, before its volume was upgraded, `752be7c` took 4,023 MiB with a 1,536 MiB cache and 3,004 MiB with a 768 MiB cache.

**24 stores at full speed, 24 GiB of memory, staggered (`00b32c7`, level 1 of 128 MiB).** One run each, with 1,000,000 records per store and 2 records/tx. The machine was otherwise idle: other programs used 0.05 to 0.07 cores. RocksDB has a database per partition:

| Metric | `xf`, 768 MiB cache | `xf`, 1,536 MiB cache | RocksDB (split DBs) |
|---|---:|---:|---:|
| Throughput, raw (rec/s) | 129,411 | 124,128 | **309,207** |
| Throughput with deferred compaction (rec/s) | 129,411 | 124,128 | **203,700** |
| Time to finish deferred compaction (s) | **0** | **0** | 40.2 |
| CPU time after fill, all threads (s) | 885.0 | **842.7** | 921.6 |
| Settled write amplification | 4.57× | 4.57× | **2.76×** |
| Disk traffic after fill, read and written (MiB/s) | 582 | 571 | 600 |
| Peak process RSS (MiB) | **3,149** | 4,293 | 3,235 |
| Files at end (MiB) | 26,600 | 26,600 | **19,874** |
| Transaction latency (p99 / p99.9 / max, ms) | 11.0 / 29.4 / 259 | 11.3 / 26.7 / 268 | **3.3 / 8.7 / 161** |
| Fill time (s) | 606.4 | 607.1 | **296.5** |

RocksDB processes 1.57 times as many records/s as `xf`, with its deferred compaction counted. Both engines move 571 to 600 MiB/s, about what the volume allows. `xf` uses about 5 of 16 cores after filling. So the disk probably limits it, and not the CPU. `xf` moves 4.6 KiB over the disk per record, and RocksDB 2.0 KiB before its deferred compaction.

RocksDB's settled write amplification of 2.76× (1.91× during the 78-second steady phase alone, plus 40.2 seconds of deferred compaction) belongs to this short run. At the fixed rate above it was 5.81×. A longer run at full speed may favor `xf`, but we have not measured one.

With a 768 MiB cache, `xf` peaks 86 MiB below RocksDB and uses 4% less CPU time after filling. Including the fill, it uses 8% more: 2,863.6 s versus 2,652.3 s. RocksDB's deferred compaction takes another 105.9 s, which brings the difference to 4%. The larger cache did not raise throughput. [DESIGN.md](DESIGN.md#speed) records the direction since `v0.0.3`: write fewer bytes. The smaller level 1 is the first step. Tuned cycles and level growth remain open, and a stronger codec is deferred.

**Scans after `4b6e164`.** A scan of 20,000 pairs in memory took 779 µs at `752be7c` and 1,278 µs at `4b6e164`. One of the changes had stopped the compiler from inlining 17 small functions across files. `2ff750b` marks them `@inline(always)`, and the scan takes 600 µs. Of the `v0.0.2` runs above, only those of 24 stores at full speed (`00b32c7`) include that fix; those of `4b6e164` do not. `a91f37b` includes it too.

**Not measured yet:** the full comparison on NVMe at `4b6e164` or later, and these workloads on `v0.0.2` itself. The [findings](../compare/FINDINGS.md#scans-from-disk) have shorter NVMe runs of some commits after `09c47fe`.

### Large store (>RAM: 8–9 GiB on disk, 1 GiB cgroup RAM)

We measured these runs on earlier commits: `55f17e2` for 10M/4M records and `f820499` for 25M records. The store retained 2,000,000 completed requests. Its data on disk occupied eight times the total memory available, including page cache ([compare/FINDINGS.md](../compare/FINDINGS.md#a-store-larger-than-memory)):

| Metric | NVMe (`xf`) | NVMe (RocksDB) | EBS (`xf`) | EBS (RocksDB) |
|---|---:|---:|---:|---:|
| Throughput (rec/s, 25M NVMe / 4M EBS) | 6,920 | **7,150** | 1,850 | **2,390** |
| Throughput, incompressible values (rec/s) | **6,210** | 5,870 | 1,730 | **1,950** |
| CPU time, 25M NVMe (s) | **2,400** | 3,710 | — | — |
| Write amplification / disk reads, 25M NVMe | **5.6× / 324 GiB** | 10.0× / 563 GiB | — | — |
| Latency at 1,000 rec/s (p99 / p99.9 / max, ms) | 3.0 / 4.7 / 12 | **2.3 / 3.1 / 5.2** | 45 / 84 / 133 | **15 / 28 / 50** |

On NVMe, `xf` processes 6,920 rec/s versus RocksDB's 7,150. It uses 35% less CPU, with 44% lower write amplification and 42% fewer disk reads. On EBS, RocksDB is 29% faster and has lower latency at 1,000 rec/s. In these commits, `xf` scans fetched one block at a time per level, and whole-key Bloom filters cannot skip empty prefix scans. Each scan took 1.1 ms versus 0.6 ms.

### Day-long soaks with more data than RAM

`trial/soak/` compared two replicas for 24 hours in each of two runs: one on engine `721945b`, the other on `a8d1c93` with Blood `0.0.23`. In the second run, each replica applied **50.8 million records** and ended with 78 GiB of files. The replicas shared 16 GiB of RAM.

- **Correctness:** All **15,083 roots** that both replicas defined matched. Every read matched the expected result (545 million gets, 180 million scans). A final scan of all data also matched between replicas.
- **Faults:** The harness injected 93 kills and 108 power cuts, and rebuilt a replica from an export 5 times. After each recovery, the store retained everything it had reported as durable.
- **Latency:** From the sixth hour to the end, p99 stayed at about 6 ms per record. The slowest record took 9.8 s. It was a checkpoint, which synchronously finishes the cycle's remaining compaction.
- **Memory:** At 570 records/s, process memory grew by about 150 MiB per hour, reaching at most 4.4 GiB. Restarting the process reset that growth. The cause was allocator fragmentation from many small table-index allocations, rather than a leak. Since `0.0.1`, each index uses one buffer. At the end of the 16-minute soak, the allocator held 26 MiB instead of 364 MiB. In `0.0.2`, the table's first and last keys share that buffer (Section 5).

The first run had similar results: 48.7 million records and 13,747 equal roots ([FAULTS.md](FAULTS.md#days-with-more-data-than-memory)). More recently (2027-01-01), a **6-hour LazyFS power-cut disk soak** on `487f668` (`trial/soak/small.sh disk`, 1/64 scale, 2 GiB cgroup, `judge=0` so performance/resource limits were not judged) passed cleanly across **1,560,516 records, 31,860 roots (25,271 equal in both replicas), and 758 simulated power cuts** on replica `b` with zero errors. However, all releases are newer than both 24-hour runs, and neither 24-hour run covers the post-`a8d1c93` changes (`Env`, slab memtables, packed indexes, `XFM8`/`XFT5`, concurrent read-mostly locks, lock-free `Reader` clones, chunked compaction reads, Blood `0.0.30`, and `Store::read_config`). **No release has had a 24-hour soak yet.**

---

## 10. Claims-to-Evidence Map and Trusted Computing Base

| Claim | How to check it |
|---|---|
| Production code in `engine/` asks only for `TableFiles` and `Operators`, and has no clock, filesystem, or scheduler capability; tests may have them | `engine/package.blood` (`caps: []`, and `test_caps` for tests) + `blood test engine/` |
| Compaction backlog and per-record work stay bounded | `proof/run.sh` (`proof/budget.lean` + 12,000 conformance cases) |
| Publish/export models satisfy their properties under up to 3 faults within the modeled bounds | `blood test engine/tests/publish_order_tests.blood`, `engine/tests/export_order_tests.blood`, `disk/tests/publish_conformance_tests.blood`, `disk/tests/export_conformance_tests.blood` |
| Rule 2 disk exclusion holds across threads and faults | `DiskPermit` (`disk/directory.blood`, `disk/turn.blood`, `gate/rules.blood`), `disk/tests/every_order_tests.blood` & `trial/simulate.sh` |
| Stores that share an `Env` build the roots that each builds alone, also when short of memory and across simulated crashes | `blood test engine/tests/env_tests.blood`, `engine/tests/metadata_budget_tests.blood`, `engine/tests/oversize_store_tests.blood`, `disk/tests/env_simulation_tests.blood` |
| Scan and snapshot slots are never lost or given twice, also while stores close under their readers | `blood test engine/env_slots_tests.blood` |
| `Reader.get` agrees with the store, and takes no snapshot for an answer in memory that fits in one slice | `blood test engine/tests/reader_get_tests.blood` |
| Recovery passes the exercised Linux power-loss and `fsync` `EIO` cases | `sudo trial/replay.sh` (`dm-log-writes`) & `sudo trial/flakey.sh` (`dm-flakey`) |
| A store on a full disk recovers after repeated failed opens, with its reserve whole, and a damaged store does not stop its neighbor | `blood test disk/store_tests.blood` |
| Stores handle a read-only directory, `EMFILE`, and late handles on a real operating system | `cd rust && cargo test --release --test os_faults` |
| The current format's bytes match its golden files on x86-64 and ARM64 | `blood test disk/tests/golden_tests.blood` & `.github/workflows/gate.yml` |
| Rust FFI boundary passes the exercised panic and fuzz cases under sanitizers | `trial/boundary.sh` (ASan + UBSan) & `cd rust && cargo test --release` |
| The benchmark figures of Section 9 | `compare/summary.tsv` has a line for each run in the tables of Section 9; `trial cost` repeats the timings of single calls |
| Mutation analysis covers all 51 production files of `engine/` and `disk/`, and records surviving mutants | `gate/mutants.blood` (`MUTATED`), `gate/mutate.sh` + `gate/survivors.tsv` |

### Trusted Computing Base

The trusted computing base and caller obligations fall into five groups:

1. **The Blood compiler and runtime (`0.0.30`).** Both are pre-alpha. We run native tests and sanitizer builds, compare reference format bytes across x86-64/ARM64, and keep the external log authoritative.
2. **`pkg/verify` and Lean 4.35.** We trust them to check the models and proofs.
3. **BLAKE3 collision resistance** for table naming and integrity.
4. **Atomic `rename` and durable completed `fsync`.** If a sync reports success without making data durable, the store refuses to open or rolls back within `LogRange` (given surviving files and retained log history); it never silently serves a gap.
5. **The caller follows the six duties in [INTEGRATING.md](INTEGRATING.md).** These include making log records durable before applying them, using deterministic non-expanding operators, and writing periodic checkpoints.
