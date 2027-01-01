# Bounded Node Memory

**Status.** Steps 0–6 are built and are described here as they are. Step 7 is optional and not
started (section 10).

`xf` puts correctness first, availability second, and steady, predictable performance ahead of peak
throughput. This note describes the memory budgets an `Env` enforces and what they do not cover.
`Env` budgets bound the accounted engine pools: memtable and snapshot slabs, the shared block
cache, oversize steps, table metadata, and scan and snapshot slots. They do not bound all memory a
process allocates and are **not a hard process RSS ceiling**: uncounted allocations can still
exceed them and contribute to OOM (section 8). When an accounted budget fills, `xf` shrinks an
elastic pool or fails loudly with a typed error.

Local memory pressure never changes stored bytes. `xf` never ends a cycle, writes a checkpoint, or
drops an entry because one node is short of memory. Every relief action preserves byte-identical
roots across replicas.

Words in *italics* such as *measured*, *calculated*, and *estimate* show where a figure comes from.
[DESIGN.md](DESIGN.md) explains cycles, memtables, levels, and roots. The store limits named here
live in [`engine/config.blood`](../engine/config.blood), and the environment limits in
[`engine/env_config.blood`](../engine/env_config.blood).

---

## 1. Architecture: One Explicit `Env`

An `Env` is a counted handle to the memory that several stores share. It is not a process singleton:
a host may put every store in one `Env`, or give separate workloads—for example replicated
partitions and bulk local metadata—separate `Env`s. The configured budgets of those `Env`s sum.
The budgets bound the accounted pools listed in section 2, not total process RSS; section 8 lists
the uncounted memory. Every store belongs to exactly one `Env`.

- `Store.create_in`, `Store.open_in` and `Store.import_in` put a store in a shared `Env`. In
  `disk/` they take an optional handle, which is theirs to give back, and make a private `Env`
  without one.
- `Store.create`, `Store.open` and `Store.import` make a private `Env` with
  `EnvConfig.for_store`, sized for that one store. Its memory goes when the store closes, even if a
  snapshot or reader handle outlives it.
- `disk/`, `embed/` and `rust/` expose both forms. The Rust crate reclaims a stopped store when it
  is dropped.

Memory falls into three groups:

1. **Reserved per store at `open` or `import`:** the slabs its own active and flushing memtables can
   need, plus one reserved scan slot and one reserved snapshot slot for its writer. With
   `EnvConfig.shared_memtables`, stores share the slabs instead (section 2.3).
2. **Shared by the stores in one `Env`:** the block cache, the snapshot slab pool, reader scan and
   snapshot slots, the oversize step budget, and the table metadata budget that can borrow from the
   cache.
3. **Per store, not charged to an `Env` pool:** the reusable `WorkBuffers` that a store grows at
   first use. *Measured* with the default configuration, a store keeps 5.0 MiB after an ordinary
   flush. A buffer that a rare large record made too big is freed after its use (section 4). The
   lock of a store has eight seats of 128 bytes for its readers, allocated at `open`.

Two rules keep one store from hurting another:

- **No thread holds the locks of a store and of `Env` at once.** Before a record enters the
  memtable, the store counts under its own lock how many slabs it lacks, releases the lock, takes
  them from `Env`, and locks its state again. What it frees goes back the same way. Only
  [`engine/read_handle.blood`](../engine/read_handle.blood) and
  [`engine/write_handle.blood`](../engine/write_handle.blood) use both locks, never nested, and
  [`gate/layers.tsv`](../gate/layers.tsv) forbids the files below it to use each other.
- **Nothing under the lock of `EnvBook` can fail or allocate.** Critical sections do small
  infallible bookkeeping only. Slab zeroing, allocation and freeing, cache resizing, and caller
  checks run outside the lock, so a trap inside one store cannot poison `Env` for the others.

`Env.new` allocates its fixed lists once: up to 4,096 stores and 65,536 free slabs. A store refused
because the store list is full fails with `MemoryFull`. Slabs returned beyond the free-slab cap go
back to the system outside the lock. There are no runtime growth loops.

---

## 2. Memtable Slabs and Snapshots

### 2.1 Slabs and per-store reservations

Memtables store entries in uniform **1 MiB slabs**. The slab size is fixed (`SLAB_BYTES` in
[`engine/slabs.blood`](../engine/slabs.blood)); there is no per-`Env` slab-size setting. Bodies span
slabs, and so do keys longer than the 4 KiB key prefix kept beside an entry header.

**What a cycle counts.** An entry counts for its key, its body and 26 bytes towards
`memtable_bytes_max` (`cycle_cost` in [`engine/config.blood`](../engine/config.blood)). In a slab it
takes a header of 20 bytes, and its place in the B+ tree takes about 9 more in the worst case. So a
memtable of tiny entries takes little more memory than its cycle counts. Through format `XFM5`, an
entry counted for only 9 bytes there, and tiny entries took more than three times what was counted.

Nothing else changed its unit. `record_bytes_max`, the sizes of tables and levels, and the work of a
flush still count 9 bytes for each entry (`Entry.bytes_len`). So a store accepts the same records as
before.

**What a store reserves.** At `open`, a store reserves slabs for two memtables:

| memtable | cost at most | default, bytes | slabs |
|---|---|---:|---:|
| the last cycle's, until its flush ends | `memtable_bytes_max + R` | 45,671,297 | 50 |
| the next one, until 1/16 of its cycle | `ceil(memtable_bytes_max / 16) + R` | 14,214,017 | 17 |

`R` is the most that one record can cost. The record that reaches a limit goes in whole, so each
memtable can go over its limit by one record. A record of empty entries costs the most:

```text
R = record_bytes_max + 17 * floor(record_bytes_max / 9)
  = 4,194,304 + 17 * 466,033 = 12,116,865 bytes with the default configuration
```

`memtable_slabs_for(cost, slab_bytes)` in [`engine/slabs.blood`](../engine/slabs.blood) gives the
slabs for a cost `C`, with slabs of `S` bytes:

```text
e      = floor(C / 26)                          the most entries that C allows
raw    = 20 * e + max(C mod 26, 5)              20 bytes each, and what is left of C
skips  = floor(raw / (S - 4,116)) + 1           the ends of slabs
stored = raw + skips * 4,116
nodes  = L + ceil(L / 15) + 8                   where L = ceil(e / 30) leaves
slabs  = ceil((stored + 256 * nodes + 4,372) / S) + 1
```

This holds for every number of entries that can cost `C`, not only for `e`. Taken together, `d`
entries fewer add less than `8.1 * d + 4,116` bytes to `stored`, and save more than `8.5 * d - 256`
bytes of nodes. One entry fewer can save no node at all, since nodes and slabs come whole. The 4,372
bytes make up for that: they are 4,116 and 256. The comment of the function has the proof.

A larger `C` never needs fewer slabs. That is why at least 5 bytes count as left: without them,
`raw` would drop by 5 at each multiple of 26. Tests in
[`engine/slabs_tests.blood`](../engine/slabs_tests.blood) check this, and the bound for every number
of entries at both costs of the default configuration, and at other costs and slab sizes.

With `Config.default()` that is **67 slabs, or 67 MiB, per store**, and 1.57 GiB for 24 stores. It
was 139 MiB and 3.3 GiB before `XFM6`. The plan for this step said about 42 MiB, but it left out
that a record of tiny entries can cost almost three times its `record_bytes_max`. The test "a record
of tiny entries fits into the reservation just below both limits of a cycle" in
[`engine/tests/env_tests.blood`](../engine/tests/env_tests.blood) applies such a record one byte
below each limit. It shows that both fit, and that a reservation without the 17 extra bytes would
have been too small.

**What this costs.** Cycles end sooner, because each entry counts for more. In the one-store runs of
[`compare/`](../compare/FINDINGS.md#002-on-a-faster-ebs-volume), 13 cycles ended where 11 did before.
The store wrote 4.59 bytes for each byte received, up from 4.28. Two changes contribute. We measured
them apart in the small soak, by what a checkpoint writes there: 37% of the increase came from the 26
bytes, and 63% from the smaller blocks of `XFT4` ([`limits.tsv`](../trial/soak/limits.tsv)).

`EnvConfig.memtable_bytes_max` is the total that all stores in the `Env` may reserve for their own
memtables. A store that cannot reserve its slabs is refused at `open` or `import` with
`MemoryFull`. Because active and flushing memtables are reserved before admission, **`apply` never
waits for or fails because of the slab pool.** Section 2.3 describes the other mode, in which stores
reserve nothing.

In a shared `Env`, a store reserves its memtables **last**, after `Env` has counted its table
metadata and the store has read its tables. A disk error before that returns its metadata count; a
trap during `open` does not, because the host has no store id to reclaim yet (section 6).

### 2.2 Snapshots that keep memtables

Only memtables that snapshots need use the shared **snapshot slab budget**
`EnvConfig.snapshot_slab_bytes_max` (default for one store: `LocalOptions.snapshot_memory_bytes_max`,
256 MiB).

- When the total snapshot-only slabs of all stores exceed the budget, `Env` raises its expiry
  **watermark** past the oldest memtable that only snapshots need. When the owning store next
  responds, it expires those snapshots (`SnapshotTooOld`) only if the total still exceeds the
  budget then. A store without records cannot respond, so the snapshots of other stores go in its
  place.
- When a flush leaves a memtable to snapshots alone, the store asks `Env` first whether that would
  exceed the budget. If its own snapshots then have to go, they expire before `Env` counts the
  memtable for snapshots or gives out a slab in its place. They have to go if they are the oldest,
  or if the rest would exceed the budget even without the older ones of other stores. That is always
  so for a memtable that is larger than the whole budget. So a store never takes the total over the
  budget with a snapshot that is itself due to go. An open scan does not delay this: it copies what
  it reads under the store's lock, so its next read fails with `SnapshotTooOld`.
- One store can keep memtables of several ages. `Env` knows the size and the age of the oldest, the
  size of all, and the age of the newest. So if another store's snapshot falls between those ages,
  `Env` counts on the oldest memtable alone to go first. With three memtables or more, this can
  count one that would go too. Then a snapshot can expire sooner than it had to, but the total never
  exceeds the budget for that reason.
- A snapshot that is older than the end of its cycle keeps the memtable of its cycle. A snapshot
  taken after that cycle ended moves to the flush tables when the flush becomes visible; an already
  open `Scan`, or a multi-lock `Snapshot.get`, keeps the older memtable until it closes.
- A store frees a memtable whose snapshots were released at its next record, or when it closes.
  Until then, what stores without records keep can exceed the snapshot slab budget, and so can what
  a few cycles leave behind.
- Each store also obeys its local `LocalOptions.snapshot_memory_bytes_max` and
  `snapshot_disk_bytes_max`. Those expire the oldest snapshots of that store when a cycle ends or a
  root is published.

`EnvStats.snapshot_slab_bytes` reports what snapshot-only memtables hold now. The `prefault`
option takes all slabs of `memtable_bytes_max + snapshot_slab_bytes_max` from the system at `Env`
creation. It is off by default; an `Env` with `prefault: true` fails at boot if the machine is short
of memory or the slab count exceeds 65,536.

### 2.3 Memtables that stores share

A host with many partitions and large records cannot reserve for all of them. With
`record_bytes_max` and `memtable_bytes_max` at 68 MiB, one store reserves 525 slabs, though it rarely
needs more than a few. `EnvConfig.shared_memtables: true` lets such stores share one pool. It is off
by default, and changes neither what a store writes nor its roots. (Such a store also has to set
`level_1_bytes_max`, which may not be less than `memtable_bytes_max` and is 64 MiB by default.)

**Admission.** A store reserves no slabs, so `EnvStats.reserved_memtable_bytes` is 0. The budget for
table metadata and the length of the store list still limit how many stores fit. The list has a place
for each MiB of `memtable_bytes_max`, and 4,096 at most. A store without records takes no slab. One
with records takes at least two.

**The limit.** Memtables of all stores together never take more than `memtable_bytes_max`. That
counts active and flushing memtables, and the free slabs that stores keep for their next one. It is
`EnvStats.active_memtable_bytes`, and `Store.memtable_bytes` is each store's part of it.

Memtables that only snapshots need have a budget of their own, `snapshot_slab_bytes_max`, as in
section 2.2. They can exceed it only while the snapshots that have to go are those of another store,
which has yet to respond.

- **A record goes in whole or not at all.** Before the store writes the first byte of a record, it
  works out the most slabs that the whole record can need, and subtracts the free ones that it has.
  It then takes all others from `Env` in one turn of the lock. If `Env` has too few, it takes none.
  The newest memtable never counts for more than `memtable_slabs_for` of what its records cost.
- **Only that step can raise the total.** When a snapshot lets go of a memtable, the store gives as
  many slabs back in the report that says so. They never become free slabs that nobody counted.
- **A store never waits for itself.** If the slabs of its own last memtable would be enough, it
  writes that memtable to tables first. If a helper has that work, `is_waiting` says that the record
  has to wait for it.
- **Nobody gets the slabs in between.** Before that flush, the store takes from `Env` what the record
  needs beyond those slabs. If `Env` has too few, the store refuses the record and does not flush.
  The slabs then stay with the store until the record is in, also if a root has to be published
  first. If a snapshot keeps the old memtable, that one moves to the budget for snapshots, and the
  store takes as many other slabs in the same turn of the lock. If that snapshot has to expire, it
  does so before this, and the store uses the slabs of the old memtable again.

**Free slabs.** A store keeps the slabs of a finished memtable for its next one.
`Store.trim_free_slabs` gives all of them back. A store also does that itself when a cycle or a flush
ends while the memtables of all stores take more than three quarters of `memtable_bytes_max`. It then
keeps only the slabs for a record that it is about to write. `Env` keeps free slabs only up to what
the stores do not use of that budget, and gives the rest back to the system. With `prefault: true` it
keeps those of the snapshot budget too.

**When a record is refused.** `apply` fails with `MemoryFull` before it writes any of the record.
The applied, defined and durable LSNs, the memtable and the roots are as before. `xf.disk` publishes
no root for such a refusal. If a helper has published one, the store notices that only when a record
goes in, or when the host calls `publish` or `notice_published`. Only a refusal for want of room for
tables can come after a waiting root was published: see section 5.3.

The store's snapshots and slabs are as before too, unless the tables of all stores also exceed their
budgets. Then the store first lets go of its own snapshots that keep old tables, and may give back
free slabs, before it finds that slabs are missing. This order is deliberate. Another store may hold
the slabs and be refused for want of room for tables. If this store kept its old tables until it had
slabs, the two could wait for each other for good.

- **What happens on 24 replicas of the same size?** The refusal is local. It depends on which stores
  share the `Env` and on how far each has come, so one replica can refuse a record that the others
  have applied. If all hosts have the same stores, all can refuse at about the same time. Roots stay
  equal either way, because the same record goes in later. A replica that made room with its last
  memtable defines that root some records earlier than the others. So compare roots that name the
  same LSN.
- **What clears it?** Never skip or replace the record. Apply it again after one of these:
  1. Call `trim_free_slabs` on the other stores. That is enough only if they have as many free slabs
     as the record lacks. It frees no memtable that still has records, and no table metadata.
  2. Put a checkpoint in the log of the store with the largest `memtable_bytes`, then trim that
     store. A checkpoint without writes needs no new slab, so a full pool does not refuse it. It can
     still be refused if tables exceed their budgets (item 4), or because the last root is not
     published yet. `xf.disk` publishes that root itself.
  3. Close a store, or call `Env.reclaim` for one that trapped.
  4. If tables exceed their budgets too, call `publish` on the refused store. That lets go of the
     tables that only the root before the waiting one needs, also if a helper has published that
     one already. Other stores may be refused until those tables are gone.

  Waiting is enough only if other stores go on to end their cycles.

- **What about [records that do not wait](DESIGN.md#records-that-do-not-wait)?** `try_apply_record`
  refuses a record like `apply_record`, and lets go of tables before it looks for slabs in the same
  way. That includes a record for which even the slabs of the store's own last memtable would not be
  enough, also while a helper still writes that memtable. If they are enough, it takes them if that memtable is in tables, and otherwise only declines
  the record, since a flush will give them back. A sealed memtable
  counts like any other that is on its way into tables: it keeps its slabs until they are written,
  and then only snapshots can hold on to them.

**How large should the pool be?** At least as large as one store alone can need. Otherwise a record
can be refused for good, even with nothing else in the pool. That is `memtable_slabs_for` of
`memtable_bytes_max + R`, as in the first row of the table in section 2.1:

| `memtable_bytes_max` and `record_bytes_max` of the store | one store alone, at most | reserved by default |
|---|---:|---:|
| 32 MiB and 4 MiB, `Config.default()` | 50 slabs | 67 slabs |
| 68 MiB and 68 MiB | 298 slabs | 525 slabs |

The worst case is a record full of empty entries. A 68 MiB record of large values needs about 70
slabs, so a pool of 256 MiB takes such records but not every record that the configuration allows.
`Env` lets the store in either way, because it cannot know what the log will hold.

---

## 3. Shared Block Cache

All stores in an `Env` share one S3-FIFO block cache, budgeted by `EnvConfig.cache_bytes_max`
(default for one store: `LocalOptions.cache_bytes_max`, 64 MiB). Blocks are keyed by their BLAKE3
`ContentId`, so sharing never changes a read or a root hash.

- **At most 64 shards.** A shard has its own lock and byte cap. The cache uses fewer shards when
  fewer than 64 would leave each with less than 256 KiB, so a small budget still keeps blocks. A
  shard keeps no block larger than its share.
- **Variable-size blocks.** Blocks are sized by their content, not fixed slots. Nobody has evaluated
  fixed slots yet (section 10).
- **Resizing.** `Env.resize_cache` changes the host budget. Shards that lose memory give it up
  first, so the cache never holds more than the larger of the two budgets at any moment. Table
  metadata can take part of the cache budget; `EnvStats.cache_bytes_max` reports what is left for
  blocks now.
- **Sharing and lifetime.** Closing one store leaves its cached blocks for the others. A private
  `Env` empties its cache when its store closes. The 64 shard structures take about 42 KiB beyond
  any cache budget.

---

## 4. Work Buffers and the Oversize Budget

Each store keeps one `WorkBuffers` set ([`engine/job.blood`](../engine/job.blood)) that moves from
each flush to the compaction halves after it and on to the next flush. It holds the table builder
with its compressor and key hashes, the two `EntryList` buffers that a flush copies entries to, and
the two `RunBuffers` sets that compaction reads with.

- **Grown at first use, not reserved at `open`.** Most buffers keep at most 1 MiB
  (`WORK_BUF_KEPT_BYTES`). The finished-block buffer keeps
  `2 * (table_bytes_target / TABLE_PIECES) + WORK_BUF_KEPT_BYTES`, which is **5 MiB** with defaults.
  *Measured* after an ordinary flush with defaults, that buffer holds about 4 MiB and the whole
  buffer set about **5.0 MiB**. A buffer that a rare large record made too big is trimmed or freed
  after the block or table that needed it, so an idle store does not hold it.
- **Flushes stop within a key.** A flush slice copies at most 256 KiB of entries and one entry. It
  combines the versions it copied, carries one pending entry to the next slice, and never copies
  all versions of a hot key into memory at once.
- **Compaction reads in 256 KiB chunks.** Each uncached `RunReader` buffers whole blocks up to
  `READ_CHUNK_BYTES` (256 KiB) at a time while walking a table sequentially — at most 512 KiB
  across both readers while a compaction job is running or paused between records. Each chunk is
  dropped as soon as its last block is unpacked, the table ends, or the job finishes, so a store
  between compaction jobs keeps 0 bytes for it. Blocks larger than 256 KiB bypass the chunk buffer
  and read directly under the oversize gate.

Blocks and entries larger than 1 MiB use the shared **`EnvConfig.oversize_bytes_max`** budget across
all stores. The default from `EnvConfig.for_store` is `7 * (record_bytes_max +
block_bytes_target)`, about 28.1 MiB with `Config.default()`, and at least 1 MiB.

- **A step takes a turn for the sum of its large buffers:** reading a block, unpacking it, merging
  one key, combining one flush slice, and ending a table. A buffer of 1 MiB or less counts for
  nothing, so ordinary records take no lock.
- **First in, first out.** A small request does not overtake a large one that is already waiting. A
  step that needs more than the whole budget waits until nobody else has a turn and runs alone.
- **No store lock while waiting or holding a turn.** A store takes at most one turn at a time,
  only for a flush or compaction step, and waits for nothing but the disk while it holds the turn.
  Queue slots and semaphores are allocated in `Env.new`; a turn allocates nothing.
- **Traps do not hold peers.** The host calls `Env.release_oversize` as soon as a call that flushes
  or compacts traps, on the thread that trapped. `Store.close` and `Env.reclaim` also end a turn. A
  waiting thread keeps its place in the queue.

---

## 5. Reads, Scans, and Table Metadata

### 5.1 Scan and snapshot slots

Each store has **one reserved scan slot** and **one reserved snapshot slot** for its writer thread.
All stores in an `Env` share `EnvConfig.scans_max` reader scan slots (default 32) and
`EnvConfig.snapshots_max` reader snapshot slots (default 1,024; each `Snapshot.share` counts as
another). Both have a maximum of 65,536, and zero refuses every reader scan or snapshot.

- Taking a slot and giving it back take no lock of `Env`:
  [`engine/env_slots.blood`](../engine/env_slots.blood) counts them with atomic operations, and a
  store that closes takes its own off the shared count exactly once. While another store closes, a reader can be told `TooBusy` a moment before the slot
  is free. That changes no root, and the caller tries again as for any other `TooBusy`.
- A scan takes a slot before locking the store's `ReadState` and returns it after releasing its pin,
  outside that lock. `Scan.close` returns it.
- `Store.snapshot` uses the writer's reserved slot when free; a second writer snapshot, a reader
  snapshot, and a `Snapshot.share` use the shared pool. `Reader.snapshot` and `Snapshot.share` never
  take the writer's reserved slot.
- When a shared pool is exhausted, `scan` or `snapshot` fails with retryable `TooBusy`. The writer's
  reserved slots keep `apply` unaffected.
- `Store.close` and `Env.reclaim` release all of the store's slots at once. A trapped store never
  holds slots from healthy peers.
- `Reader.get` takes a slot only when a block that it needs is not in the cache, or when the key's
  complete entry versions in a memtable exceed one slice (more than 4,096 versions or 256 KiB
  across multiple versions, counting the base value and operands together; a single larger entry
  still fits in one slice). It returns the slot before it returns.
- **Pin bound:** one store holds at most `snapshots_max + scans_max + 2` pins. An open scan keeps
  the pin of its snapshot after the snapshot is released, so scans count too; the 2 are the
  writer's reserved snapshot and scan slots.

### 5.2 Reads of keys with many operands

`Store.get`, `Snapshot.get`, `Reader.get` and scans copy a key with many operands in bounded slices, each under
its own lock. One slice is at most 256 KiB of entries or 4,096 versions, whichever comes first, and
always includes one version even if larger. One lock passes at most two slices (or one slice plus
one larger entry). A read continues from an entry's position and header, not from a tree place, so
a leaf split between locks does not lose its place. Operators combine versions between locks; by
[their laws](DESIGN.md#merge-operators-and-filters), a result with its key is at most
`record_bytes_max`.

### 5.3 Table metadata budget

Every open store keeps the table indexes, filters and footers in memory. Their size depends on the
data, so they cannot be reserved at open. All stores in an `Env` count them against one
`EnvConfig.metadata_bytes_max` budget (default for one store: `EnvConfig.for_store` sets the
maximum, 64 TiB; a shared host sets its own limit).

- **What counts:** the index, filter and footer of every table that a store or one of its snapshots
  holds (`tail_bytes`), 8 bytes per block, the first and last key of each table, and each table list
  once. A store counts its visible state, both roots, snapshots and exports, and the first half of a
  cycle while the second half reads it. Each change is counted at once; `Store.close` and
  `Env.reclaim` remove the store's part.
- **Admission:** from four fifths of the budget on, no new store is admitted beside others; a single
  store may use all of it. `Store.open_in` counts the manifest's minimum (tail and both keys) before
  it reads the first table, then adds 8 bytes per block as it reads each table. A private
  `Store.open` skips that pre-accounting because its `Env` is sized for one store. A store rejected
  before reading a table reads nothing. Memtables are reserved after that.
- **Cache borrowing:** tables beyond `metadata_bytes_max` take the difference from the block cache.
  Blocks and tables then stay within the sum of both budgets. When the table budget is met again,
  the cache gets that memory back up to the host's `cache_bytes_max`.
- **Snapshot expiry for old tables (per store):** if tables still exceed both budgets, each store
  that applies a record, publishes a root, or ends a cycle expires its own oldest snapshots that
  keep replaced tables. It does not compare ages with another store; a snapshot of another store
  can stay while a newer one of this store expires. An idle store keeps its snapshots and their
  tables until its next record or its close. **Snapshot memtables are different:** their expiry
  uses the cross-store watermark in section 2.2, so the oldest of all stores goes first.
- **`MemoryFull` on `apply` (global to the `Env`):** if tables still exceed both budgets after the
  store has let go of its own table-pinning snapshots, the incoming `apply` fails with retryable
  `MemoryFull`. This condition is global to the `Env`: tables held by any store can make any store's
  `apply` fail. The record is not applied, so the applied LSN, keys and values are unchanged and the
  same record can be applied again with the same roots. Before failing, the call may have shrunk the
  cache, expired snapshots (`SnapshotTooOld`), or published a waiting root (moving `lsn_durable`
  forward). Reads, snapshots, exports and `publish` still work. The condition clears once enough
  tables are freed—when the owning store runs cleanup (`apply`, or `publish` when a root waits),
  closes, or is reclaimed—or when the operator raises `metadata_bytes_max` (`Env.resize_metadata`) or
  `cache_bytes_max` (`Env.resize_cache`) sufficiently. Releasing a snapshot alone does not free its
  table metadata immediately; the owning store must run cleanup, close, or be reclaimed.
- **No stop.** Unlike an earlier proposal, metadata pressure never stops a store. Accepted work runs
  to its end; its new tables count only when handed over, so the total may briefly exceed the budget
  by what they take. The next record is refused.
- **Refused create/open/import:** `create` leaves at most its lock file if refused later, and
  `import` leaves copied tables marked unfinished; the next `create` or `import` of that path
  clears it (rules 8 and 16 of [FAULTS.md](FAULTS.md)).
- **Operator guidance:** a store refused on `apply` does not compact unless a helper has the work,
  so another store must run cleanup, close, or be reclaimed to free tables, or the budget must grow.
  Releasing a snapshot is not enough by itself: its owning store frees the tables on its next
  cleanup or when it closes. An idle store keeps its tables until its next record or close. After a
  restart, the same stores may need a larger budget because the last ones to open see four fifths in
  use.

---

## 6. Fault Containment, Zeroing, and Memory Hygiene

1. **Reclaim by store (`StoreId`).** Every store has a `StoreId` in its `Env`. A close or a host
   call after a trap returns its reservation, scan and snapshot slots, oversize turn, and metadata
   count. `Env.release_oversize(store_id)` ends a trapped large step immediately;
   `Env.reclaim(store_id)` does the rest. No name comes back within an `Env`: each of its store
   seats can be used 2^46 - 1 times, and is then left out. Once all seats are used up, opening a
   store fails with `MemoryFull`. Each host counts its own openings, so of 24 replicas only the one
   that gets there refuses. Opening its stores in a new `Env` clears it.
2. **A trapped store cannot be used again, not even to read.** No thread may still be in a call on
   it, or waiting in one, before the host calls `Env.reclaim`. The host must also close its lock
   file to open the directory again. A trapped store's slabs and table indexes are not reused:
   their memory is free once the last handle of that store is released, or never if the host lost
   one, in which case `Env` does not count it. A trap during `create` or `open` leaves the
   directory locked and, in a shared `Env`, its metadata count and store-list place held until the
   `Env` goes.
3. **Zero slabs across stores.** `slab_hand_over` zeroes a slab's bytes up to the most that any
   memtable wrote since it was zero, whenever another store takes it, outside the `Env` lock. Stale
   keys and values therefore never cross stores or break determinism. Within one store, slab bytes
   are overwritten before they are read.
4. **Fixed capacities.** No allocation happens under an `Env` lock. `Env.new` creates the book
   arrays, slab free list, shard structures, and oversize seats once.

---

## 7. Limits at a Glance

| limit reached | who sees it | what `xf` does | changes root? |
|---|---|---|---|
| Record exceeds `record_bytes_max` | Every replica alike | `RecordTooLarge`; caller applies empty batch at same LSN | no |
| Cycle reaches `memtable_bytes_max` or `cycle_records_max` | Every replica alike | Cycle ends deterministically | deterministic |
| Memtable reservation unavailable on `open`/`import` | Caller of `open`/`import` | Fails with `MemoryFull` before admitting store | no |
| Active/flushing memtable needs slabs during `apply` | Nobody | Succeeds from the store's `open`-time reservation | no |
| The same with `shared_memtables`, and the pool has too few | Writer of the store that needs them | First writes its own last memtable to tables, if that is enough. Otherwise returns retryable `MemoryFull`, and no LSN or root changes. Snapshots expire only if tables exceed their budgets too (section 2.3). | no |
| Shared snapshot slab budget exceeded | Local readers | Oldest snapshot-only memtables across stores expire (`SnapshotTooOld`); idle store caveat applies | no |
| Block cache full | Nobody | Evicts S3-FIFO blocks | no |
| Reader scan pool full | Caller of reader `scan` | `TooBusy`; writer's reserved slot unaffected | no |
| Reader snapshot pool full | Caller of reader `snapshot`/`share`, or of a reader `get` that needs a file or reads a key whose in-memory versions exceed one slice | `TooBusy`; writer's reserved slot unaffected | no |
| Oversize step budget busy | Store helper or `apply` | Waits FIFO; trap frees the turn via `Env.release_oversize` | no |
| Metadata budget full on `create`/`open`/`import`, or four fifths used by other stores | Caller | `MemoryFull` before admitting store | no |
| Metadata budget exceeded on a running store | Writer of any store in the `Env` | 1. Shrinks shared cache.<br>2. Expires that store's own snapshots pinning old tables, oldest first.<br>3. Returns retryable `MemoryFull` on `apply` (reads stay open). Never stops the store. | no |
| OS short of memory at `Env` boot (`prefault: true`) | Node boot | Fails in `Env.new`, before serving | no |

Runtime resizing: `Env.resize_cache` changes `cache_bytes_max`; `Env.resize_metadata` changes
`metadata_bytes_max`. The snapshot slab budget, `scans_max`, `snapshots_max` and
`oversize_bytes_max` are set when the `Env` is created.

---

## 8. Uncounted Items and Known Limits

**How much a process takes.** *Measured* at `4b6e164`, with 24 stores that each applied 1,000 records a
second: the process took at most 2,876 MiB. The stores shared one `Env` with a cache of 768 MiB, and
had reserved 1,608 MiB for memtables. RocksDB, with a database for each partition, took 3,233 MiB.
[FINDINGS.md](../compare/FINDINGS.md#24-stores-at-a-fixed-rate) describes the run, `p24-1000-stagger`.
This is one workload, and not a limit.

Everything below is outside the `Env` budgets. It is bounded by code or caller behavior, or it is a
known limit of the current implementation.

- **Work buffers (`WorkBuffers`)** are per store, grow at first use, and are not reserved at open or
  charged to an `Env` budget. *Measured* typical retained size is 5.0 MiB after an ordinary default
  flush. Large buffers are trimmed after their block or table; a buffer kept between steps is not
  counted by the oversize budget.
- **Oversize budget scope.** `oversize_bytes_max` counts each large buffer but not its spare room.
  It does not count what a store keeps between steps: up to two blocks compaction reads, a block
  waiting to be unpacked, entries of an unfinished block, finished blocks waiting to be written, and
  entries a flush has just copied. It does not count copied large keys, read slices, `get` results,
  scan batches, or blocks read while a store opens. A step that runs alone can use more real memory
  than the budget it reserved.
- **Tables that a read or a compaction is in.** Compaction holds a counted share of one table for
  each of its two inputs, and a scan holds one for each run during a call. A share copies nothing. A
  scan gives its shares back before each call returns, so an idle one keeps no table that its
  snapshot does not. If a snapshot expires during a call, the tables that its scan is in stay until
  that call ends, though `metadata_bytes_max` no longer counts them.
- **Read slices and results.** No budget counts the slices that reads copy under a lock, the merged
  entries of reads, or the result that `get` allocates. `Scan.next` allocates its batches; `Scan.visit`
  lends instead. Merge results are bounded by `record_bytes_max` and the operator laws.
- **Table metadata exclusions.** `metadata_bytes_max` does not count a flush or compaction's output
  tables before they are handed over, the writer's own copy of table lists, spare capacity in
  buffers, or `Map`/`Set` overhead. `TableSet` copies held by in-progress work and snapshots are
  likewise outside the count. The total can exceed the budget by newly handed tables until the next
  record is refused.
- **Idle and trapped stores.** Idle stores keep snapshot-pinned memtables and snapshot-pinned
  tables until their next record or close. A trapped store's slabs and table indexes are not reused;
  they are freed only when the last handle is released, or never if the host loses it, and `Env`
  then does not count them. A trap during `create`/`open` also leaves its metadata count and
  store-list place held until the `Env` goes.
- **Allocator and fixed structures.** Allocator overhead, `Vec` spare capacity, and fragmentation are
  outside all budgets (the 24-store measurements once showed about 1.4 GiB of this before Step 2;
  the copy shapes have changed since). The cache's 64 shards take about 42 KiB, and `Env`'s fixed
  book arrays, oversize seats and slot seats (128 bytes for each store that fits, at most 512 KiB)
  are allocated at `Env.new`; none of that is charged to a pool. `Env` keeps a free slab only while
  the stores' own memtables can still need it within `memtable_bytes_max`. All others go back to the
  system outside the lock, so a burst of snapshots does not keep its memory. With `prefault`, those
  of the snapshot budget stay too. No `madvise` or other page-return call is used.
- **Snapshots on disk.** Table files kept by snapshots are governed by `snapshot_disk_bytes_max`, not
  by a node memory budget. A snapshot that keeps replaced tables counts its tables' metadata against
  `metadata_bytes_max` until the snapshot expires or its store drops them.
- **Prefault.** `prefault: true` covers only slabs for `memtable_bytes_max + snapshot_slab_bytes_max`;
  it does not cover excess snapshot slabs of idle stores, work buffers, cache, or metadata. It
  refuses a slab count above 65,536.

---

## 9. Verification

- [`engine/tests/env_tests.blood`](../engine/tests/env_tests.blood): reservations, admission, slab
  zeroing, shared cache, snapshot expiry order, quiet-store accounting, scan/pool limits and
  reclaim. For `shared_memtables`: refusals that leave no trace, the sum of `memtable_bytes`, the
  limit under random writes, snapshots, trims and closes, and roots equal to those written alone.
- [`engine/env_slots_tests.blood`](../engine/env_slots_tests.blood): slots taken and returned without
  the lock of `Env`, by many threads, while stores close and others get their seats.
- [`engine/tests/metadata_budget_tests.blood`](../engine/tests/metadata_budget_tests.blood): metadata
  counting, cache borrowing, per-store snapshot expiry, global `MemoryFull` on `apply`, and root
  equality under repeated refusal.
- [`engine/tests/snapshot_tests.blood`](../engine/tests/snapshot_tests.blood),
  [`engine/tests/snapshot_slots_tests.blood`](../engine/tests/snapshot_slots_tests.blood),
  [`engine/tests/read_stream_tests.blood`](../engine/tests/read_stream_tests.blood): snapshot pin
  moves, slice bounds, and scan/snapshot slots.
- [`engine/oversize_tests.blood`](../engine/oversize_tests.blood),
  [`engine/tests/oversize_store_tests.blood`](../engine/tests/oversize_store_tests.blood): FIFO
  turns, budget enforcement, trap release, and root equality while stores wait.
- [`disk/tests/env_simulation_tests.blood`](../disk/tests/env_simulation_tests.blood): multiple stores
  under a shared `Env` on the disk simulator, including `MemoryFull` and crashes.
- [`engine/tests/allocation_tests.blood`](../engine/tests/allocation_tests.blood) and
  [`gate/allocating.tsv`](../gate/allocating.tsv) (`gate/run.sh allocs`): allocation ratchets and
  direct-allocator allowlist.
- Planted faults in [`trial/planted/`](../trial/planted/) cover these invariants; `gate/run.sh quick`
  checks every planted patch still applies. The soak has its own planted faults in
  [`trial/soak/planted/`](../trial/soak/planted/).

---

## 10. Remaining Plan (Step 7)

Step 6 is done: formats `XFM6` and `XFT4` have the 26-byte cycle cost (section 2.1) and blocks that
end before they overfill `block_bytes_target` ([DESIGN.md](DESIGN.md)). Blocks of a known size allow
a cache with slots of a fixed size, which nobody has evaluated yet.

| step | work | changes roots? | effect |
|---:|---|:---:|---|
| 7 | **Optional for 100+ GiB stores:** read cold table indexes through the shared block cache. | maybe | Decouples RAM from total disk size. |

Measure every change on `trial cost`, `trial measure`, and `compare/` (one store and 24 stores, NVMe
and EBS). A change that regresses `compare/` throughput by more than 2% or raises 24-store RSS needs
an explicit decision before landing.

Decisions already settled: slabs are fixed at 1 MiB with bodies and long keys spanning; `prefault`
is off by default; no checkpoint advisory exists for memory relief (it would break determinism and
multiply write amplification); and metadata pressure never stops a store.
