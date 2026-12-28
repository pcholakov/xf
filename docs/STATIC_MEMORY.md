# Bounded Node Memory: A Proposal

**Status: a proposal, partly built. Steps 0 to 4 are done: `Env`, reserved memtables, the shared cache, the wiring through `engine/`, `disk/`, `embed/` and `rust/`, and the early release of memtables that snapshots kept. Step 5 is done too: [the buffers that a store writes tables with, and the budget for large records](#pool-3-per-store-work-buffers-and-bounded-oversize-budget), [reads of keys with very many operands](#pool-4-reserved-writer-scan-slot-and-shared-reader-scan-pool), [the writer's scan slot and shared reader scan pool](#pool-4-reserved-writer-scan-slot-and-shared-reader-scan-pool), and [the budget for table metadata](#pool-5-accounted-table-metadata-budget-and-shared-table-sets). What is still outside every budget is listed with each part. [Pool 2](#pool-2-reserved-memtable-slabs-and-elastic-snapshot-pool) says what differs from the proposal.**

`xf` puts **correctness first, availability second, and steady, predictable performance ahead of peak throughput**—we never trade consistent latency and sustained throughput for bursty peak numbers. This proposal defines a node-scoped memory model so an operator can size a server once and sleep at night: **no workload—tiny keys, scan storms, long snapshots, or failover bursts—may silently grow memory past the configured budget and OOM-kill the node.** When a budget fills, `xf` shrinks elastic pools, backpressures, or **fails loudly** instead of guessing that one more allocation is probably fine.

Words in *italics* such as *measured*, *calculated*, and *estimate* show where each figure comes from. [DESIGN.md](DESIGN.md) explains cycles, memtables, levels, and roots. All store limits named here live in [`engine/config.blood`](../engine/config.blood).

---

## 1. The Philosophy: Hard Reservations Where the Log Decides, Shared Pools Where Load Varies

An earlier draft pre-allocated all worst-case memory statically inside each `Store`. That fights an embedded, multi-partition, variable-size store: 24 stores would reserve `24 × 608 MB = 14.6 GB` (`13.6 GiB`) of virtual addresses and penalize quiet partitions, while still failing to enforce one ceiling across a host process.

A second draft went too far the other way by treating all five pools as shared and elastic. **Two pools cannot be elastic because the log—not local policy—decides how large they grow:** active/flushing memtables and table metadata. Once an elastic memtable pool fills, no store can free a slab without applying more records, so `apply` can deadlock on a quiet store or on itself—and restarting replays the exact same log into the same deadlock.

The corrected design splits node memory cleanly under an explicit **`Env`** value (not a process singleton):

1. **Explicit `Env` budgets, never a hidden global.** A host can put every store in one shared `Env` or isolate distinct workloads (for example, latency-sensitive replicated partitions vs. bulk or local metadata) in separate `Env`s within the same process. Total memory is the sum of the configured `Env` budgets.
2. **Reserve what the log forces; share what fluctuates.**
   - **Reserved per store at `open`/`import`:** each store's deterministic memtable worst case (one full previous memtable plus `1/16` of a cycle plus one max record), one small reusable work-buffer set (~4 MiB), and one reserved scan slot for the writer thread. If `Env` lacks room, `open`/`import` fails loudly with `MemoryFull` before admitting the store—protecting healthy partitions already running on the node during failover storms or misconfiguration.
   - **Shared across stores in `Env`:** the sharded block cache, the elastic snapshot-memtable slab pool, the bounded oversize work/read buffer budget, and the general reader scan pool.
   - **Accounted across stores in `Env`:** table metadata (indexes, Bloom filters, and manifests—counting old tables, new tables in progress, and snapshot-pinned tables), with escalating local relief before refusing writes.
3. **Account *real* bytes, never optimistic logical bytes.** Three *measurements* show why logical limits and naive heap layouts fail under stress:
   - **The memory of a memtable was unbounded in practice, until Step 2.** `Config.memtable_bytes_max` (32 MiB) counts 9 header bytes per entry. With 4-byte keys and empty values, one "32 MiB" `BTreeMap` memtable took **746 MiB** and **951 ms** to free (spread over later records, so no single record waited that long). In a contiguous arena B+ tree, the same entries take **65 MiB** and reset in O(1).
   - **Arena memtables are also twice as fast.** On the recorded Restate workload, writes to a prototype arena B+ tree take half the time (`240 ns` vs. `484 ns`) and half the memory (`36 MiB` vs. `67 MiB`).
   - **Copying table lists creates pauses that grow with store size.** Today the engine clones `TableSet` (including every table's owned first and last key) seven times per cycle. At 75,000 tables (~600 GiB), one copy makes 150,002 allocations and pauses for **7–11 ms** on a single record.
4. **Local memory pressure never changes stored bytes.** Unlike RocksDB, `xf` never ends a cycle or logs a checkpoint because one node is low on memory. Every relief action preserves byte-identical roots across replicas.

---

## 2. What Allocates Today (Baseline)

### How often

*Measured* with `trial measure` and Blood's `std.perf.heap_allocs()`, with files in memory. "Restate" is 265,840 records (2,154,650 writes) from `compare/`. "Random" is `trial workload 1024` (511,671 records of four writes each). No helper thread ran.

| allocations | Restate | random |
|---|---:|---:|
| per `apply` (mean) | 25 | 17 |
| per `apply` (p50 / p99 / max) | 15 / 82 / 27,160 | 14 / 34 / 436 |
| per write | 3.1 | 4.4 |
| record ending a cycle (p50 / max) | 572 / 1,292 | 2,100 / 70,924 |
| per `publish` (p50 / max) | 164 / 226 | 843 / 1,276 |
| per `get` (p50 / p99 / max) | — | 1 / 13 / 21 |

`trial cost` *measured* single calls: 7 allocations for a table `get`, 6 for a memtable `get`, 202 for a `get` merging 64 operands, 24 for an `apply` of four puts, and 478 for a scan of 20,000 pairs. On one checkpoint record, the random workload allocated 543 MB in total.

### Where each allocation lives and where it goes

| allocation today | module | bounded by | proposed home |
|---|---|---|---|
| Key and body copies per write (gone since Step 2) | `store.blood` (`Batch.record`) | `record_bytes_max` | Written straight into reserved memtable slabs |
| BTreeMap nodes, version lists, fences (gone since Step 2) | `memtable.blood` | Up to 4.2M writes/cycle | Arena B+ tree inside 1 MiB slabs |
| Snapshot-pinned & retired memtables | `read_state.blood` | `snapshot_memory_bytes_max` | Elastic snapshot slab pool (O(1) return on release) |
| Flush slices & merged entries (reused since Step 5, part 1) | `job.blood`, `entry_list.blood` | 256 KiB + 1 entry each | Per-store work buffers (~4 MiB) + oversize budget |
| Blocks read and unpacked (compaction reuses the unpacked one since Step 5, part 4) | `run_reader.blood`, `table_files.blood` | 16 KiB + 1 entry | Per-store work buffers / scan slots + oversize budget |
| Table builder blocks, hashes (reused since Step 5, part 1), tail | `block.blood`, `table.blood` | `config_table_bytes_max` | Per-store work buffers (reused across tables). The tail stays with its table |
| Merge operator outputs | `entry.blood`, caller `Operators` | `older.len() + operand.len()` | Caller writes into provided buffer |
| Cached blocks, map, S3-FIFO queues | `cache.blood` | `cache_bytes_max` (+ allocator overhead) | Shared sharded S3-FIFO block cache in `Env` |
| Scan bounds, chunks, batches | `snapshot.blood` | 1 reserved writer slot per store + `scans_max` shared reader slots | As built in Step 5, part 3 |
| `get` result buffers | `snapshot.blood` | One value | Written into caller buffer or lent in place |
| Table indexes and Bloom filters | `table.blood`, `filter.blood` | Store size (~20–100 MiB / GiB) | **Accounted** against `metadata_bytes_max` since Step 5, part 5 (single-buffer index) |
| Table lists, plans, manifests | `plan.blood`, `manifest.blood` | Number of tables | Shared immutable `TableSet` (copy-on-write levels) |

---

## 3. The Five Memory Pools of `Env`

### Pool 1: Shared Sharded Block Cache

24 independent `xf` stores today hold 24 × 64 MiB caches (~1.5 GiB, plus 23% jemalloc rounding overhead: see [FINDINGS.md](../compare/FINDINGS.md#what-the-memory-is)).

- **What sharing actually buys:** sharing does **not** remove duplicate blocks (keys differ across partitions), and stores already hold separate cache locks today. The memory saving comes from configuring a smaller total cache budget; what sharing adds is that **the smaller total budget follows the busy stores** instead of stranding cache inside quiet partitions.
- **Sharded S3-FIFO by `ContentId` prefix:** 64 or 128 shards, each with its own mutex and byte cap, so 16 cores reading 24 stores do not bounce one cache mutex or `CachedBlock.uses` cache line ([STYLE.md](STYLE.md#performance-by-design)).
- **Always safe for determinism:** blocks are keyed by BLAKE3 hash, so sharing never changes a read or root hash.
- **Keep variable-size blocks until the next format version:** fixed 17 KiB slots miss roughly half of all blocks when values are ~2 KiB, and the shared cache lands *before* the format change that ends blocks before overfilling them (Step 6). Use variable-size blocks (or size classes) first, and evaluate fixed slots only after Step 6.

- **As built in Step 3:** at most 64 shards, and fewer if each would get less than 256 KiB. A shard keeps no block that is larger than its share, so 64 shards of a small budget would keep nothing. The preset's 64 MiB is enough for all 64, with 1 MiB each. A block that takes more than that is no longer kept. A cache without shards did keep it. When the budget changes, the shards that lose memory go first, so all together never have more than the larger of the two budgets. The 64 empty shards take about 42 KiB beyond any budget.

### Pool 2: Reserved Memtable Slabs and Elastic Snapshot Pool

Each memtable grows from **uniform 1 MiB slabs** (or smaller, configurable per `Env`) drawn from `Env`'s `SlabPool`, so 500 idle stores hold at most ~500 MiB (or 0 MiB untouched) rather than 2 GiB at 4 MiB per slab.

- **Hard reservation at `open` / `import` (no `apply` deadlock):**
  - An active memtable ends only through the log, and the previous memtable releases only when *the same store* applies a record crossing `1/16` of the next cycle. An unreserved elastic pool for active/flushing memtables can deadlock permanently—and restarting replays the exact same log into the same deadlock.
  - Therefore, `Store.open` and `Store.import` **reserve** the full deterministic worst case for that store's active + flushing memtables: **one full previous memtable, plus `1/16` of a cycle, plus one max record**. If `Env` lacks that capacity, `open`/`import` fails loudly with `MemoryFull`.
  - **Only snapshot-pinned memtables share an elastic pool.** Because every open store's own active and flushing memtables are pre-reserved, **`apply` never waits for or fails on the slab pool.**
- **Arena B+ tree layout with spanning bodies and long keys:**
  - Entries append from the front of a slab (`lsn: u64`, lengths + kind + flags `u64`, key, body—never moved). 256-byte B+ tree nodes have slabs of their own, which also fill from the front, and store 4-byte positions of entries, sorted by `(key, age)`. A position counts from the start of the first slab.
  - **Bodies span slabs:** the largest valid entry (~4 MiB + header) does not fit in a 1 MiB (or even 4 MiB) slab, and entries over half a slab would otherwise waste up to 50% of slab space. When an entry's body exceeds the bytes left in its starting slab, it goes on in the memtable's next slab. Readers already copy entries out under `ReadHandle`, so reassembling a spanning body copies chunk by chunk with zero wasted slack.
  - **How long keys are stored and compared:** the header and the first `MEM_KEY_TOGETHER_MAX` bytes of a key (4 KiB) sit contiguously in one slab, so nearly every key compares directly as one `[u8]` slice. A longer key (up to `record_bytes_max`) goes on in the next slab just like a body, so B+ tree search resolves on those first 4 KiB almost everywhere and compares the rest piece by piece only on ties—with zero heap allocation. No separate copy of a prefix is needed.
- **Measured prototype vs. the `Memtable` before Step 2** (devbox, single-block prototype, 3 runs differing <5%, hash-verified identical):

| metric | Restate | random | tiny (4 B keys) |
|---|---:|---:|---:|
| Average entry size (`Entry.bytes_len`) | 133 B | 533 B | 13 B |
| Write latency: before / arena B+ tree | 484 / **240 ns** | 628 / **334 ns** | 1,537 / **457 ns** |
| Heap allocations per write: before / arena | 2.3 / **0** | 3.0 / **0** | 2.1 / **0** |
| Full 32 MiB memtable RSS: before / arena | 67 / **36 MiB** | 54 / **33 MiB** | 746 / **65 MiB** |
| Drop whole memtable: before / arena | 29 ms / **O(1)** | 16 ms / **O(1)** | 951 ms / **O(1)** |

- **As built in Step 2:** each entry also has 4 bytes for the size of all versions of its key so far, so that a flush never reads the thousands of versions of a key that nearly every record writes. So the figures above grow by 4 bytes per entry (*measured*: 75 instead of 65 MiB for tiny keys; *calculated*: ~138 instead of ~121 MiB to reserve per store under Option A), and `memtable_bytes_max` can be 512 MiB at most. Step 2 left one allocation: a copy of a key of more than 4 KiB that has several versions, to search for the last of them. Since Step 5, part 1, the search compares the two keys where they are, in their slabs.
- **Measured for the whole store after Step 2** (`trial measure` in memory on the development machine, the median of 3 runs, before / after). The files are identical:

| metric | Restate | random, 1 GiB | tiny (1,000 writes per record) |
|---|---:|---:|---:|
| Memory at most | 108 / **58 MiB** | 150 / **134 MiB** | 928 / **122 MiB** |
| Allocations per ordinary record, mean | 25 / **6** | 17 / **6** | 2,075 / **5** |
| Processor time of the run | 2.95 / **2.07 s** | 13.7 / **12.0 s** | 27.3 / **10.9 s** |
| `apply`, half within | 0.003 / **0.002 ms** | 0.005 / **0.003 ms** | 2.4 / **1.0 ms** |
| `apply`, worst | 2.1 / **1.4 ms** | 1.5 / **1.4 ms** | 39 / **8.6 ms** |
| `apply` of a checkpoint, half within | | **34** / 40 ms | |

  Two things are slower. A `get` that merges 64 operands from the memtable takes 3.3 instead of 2.1 µs. And a checkpoint reads the entries in the order of their keys, but they lie in the order of their arrival, so half of them take 40 instead of 34 ms; the longest did not change (290 ms).

- **Separate memtable cost (Option A in Step 2, Option B in Step 6):**
  - `Entry.bytes_len` (9 B header) also decides `record_bytes_max`, table cuts, level limits, and compaction work. Raising its header from 9 to 26 bytes would change all of those and refuse records that are valid today—so **`Entry.bytes_len` must not change.**
  - **Decision:** Step 2 lands under **Option A** (keeping 9-byte cycle counting so the new B+ tree memtable is verified bit-for-bit against the root hashes of the `BTreeMap` one). **Option B** (a separate deterministic 26-byte memtable cycle cost that decides *only* when a cycle ends) lands with the next format version in Step 6.
  - *Calculated* worst-case reservation per store (`1 full memtable + 1/16 cycle + 1 max record`, preset, excluding small slab rounding):

| option | format change? | reservation per store | reservation for 24 stores |
|---|:---:|---:|---:|
| **Option A:** keep 9-byte cycle counting | no | **~138 MiB** | **~3.2 GiB** |
| **Option B:** separate 26-byte memtable cycle cost | **yes** | **~42 MiB** | **~1.0 GiB** |

- **Snapshots and older memtables:**
  - When the elastic snapshot slab pool runs low, `Env` expires the oldest snapshot pins (`SnapshotTooOld`).
  - Once a cycle's flush table becomes visible at `1/16`, new reads on a snapshot taken during `[0, 1/16)` no longer need the older frozen memtable. However, an **open `Scan`** still reads that older memtable by cycle (`Scan.load_memtable` traps if it is gone), so open scans must keep the older memtable until closed. A `Snapshot.get` that takes more than one lock does the same until it returns. A snapshot pin also keeps its own cycle's memtable unless cycle-boundary snapshots get separate tracking.
- **Prefaulting and page return:**
  - `prefault` is **off by default** (opt-in `prefault: true` for strict appliances). `prefault: true` takes `memtable_bytes_max + snapshot_slab_bytes_max` of slabs from the system up front, so a node with too little RAM for those fails at boot. The cost is that Linux cannot use those pages for its page cache.
  - Demand can still go above that pool for a while. An idle store cannot let go of memtables that its snapshots keep, even once the watermark has passed them. It does so when it next applies a record, or when it is closed. Until then, further slabs come from the system. `snapshot_slab_bytes_max` can be exceeded in the same way, and for as long.
  - On Linux, `Env` can optionally return idle free slabs to the kernel via `madvise(MADV_DONTNEED)` in `disk/`.
- **No checkpoint advisory for memory relief:**
  - A follower cannot log a checkpoint, the leader is often on another node, ending cycles on one node's memory breaks [STYLE.md](STYLE.md#determinism), and frequent checkpoints are expensive (1 checkpoint per 3,000 records wrote **25 bytes per byte received**, vs. **3.3**). Instead, `Env` exposes a **gauge of memtable bytes held by quiet stores** for operator visibility.

- **As built in Step 3** ([`engine/env.blood`](../engine/env.blood)). `Store.create_in` and `Store.open_in` take an `Env`. `Store.create` and `Store.open` make one that fits the store exactly. The memory of that one goes when the store is closed, even if somebody still holds a snapshot or a reader. `disk/` adds `Store.create_in`, `Store.open_in`, `Store.import_in` and `Store.id`; `embed/` adds the `xf_env_*` calls and `xf_*_in`; and `rust/` exposes `Env` with `Store::create_in`, `Store::open_in` and `Store::import_in`, reclaiming a stopped store when it is dropped.
  - **A store reserves its memtables last,** after it has read its tables and planned its first work. So a disk error or a trap before that takes no memtables away. It also asks for room first, and reads no table if there is none. Since Step 5, part 5, it counts its tables from the start. An error gives that back, but a trap does not: see [Pool 5](#pool-5-accounted-table-metadata-budget-and-shared-table-sets).
  - **Nothing allocates under the lock of `Env`.** Its lists are fixed-capacity backing arrays allocated once in `Env.new`: up to 4,096 stores and 65,536 free slabs, or all slabs with `prefault` (`EnvConfig.validate` refuses a `prefault` above that cap). A store refused when the store list is full fails with `MemoryFull`, and slabs returned beyond the free capacity go back to the system outside the lock. There are no runtime growth loops.
  - **No thread holds the locks of a store and of `Env` at once.** The proposal ordered them instead. Before a record goes into the memtable, the store counts under its own lock how many slabs it lacks, and lets go. It takes them from `Env`, and only then locks its state again. What it frees goes back the same way, in one turn with the new count of what its snapshots keep. Only [`read_handle.blood`](../engine/read_handle.blood) uses both locks, and `gate/layers.tsv` forbids the two files below it to use each other.
  - **`Env` never expires a snapshot itself.** It stamps each one, and keeps a watermark. When the snapshots of all stores keep more than the budget, it raises the watermark past the oldest memtable that only snapshots need. The store that has it finds out at its next record, and expires those snapshots if the budget is still exceeded then.
  - **A store without records cannot do that.** The snapshots of other stores then go in place of its own. So what stores without records keep can exceed the budget, and so can what a few cycles leave behind. A store also frees a memtable whose snapshots were released only at its next record.
  - **A store counts as quiet** if it applied no record since the last call of `Env.stats`. The engine has no clock, so the host decides how long that is.
  - **A slab is zeroed when it changes stores,** as far as any memtable wrote since it was zero. That happens outside the lock of `Env`.
  - **`Env.reclaim` does not use the slabs of a trapped store again.** It gives back the reservation, and the next store gets new slabs. The old ones are free once the last handle of the trapped store is. If the host lost one, that memory stays taken, and `Env` does not count it.

- **As built in Step 4** ([`read_state_show_flush_set`](../engine/table_runs.blood)). When a flush makes its tables visible, the store moves each snapshot that was taken since that cycle ended to the new set of tables. They hold the same writes as the older memtable, so the snapshot reads the same as before.
  - **The store drops that memtable at once if nothing else needs it.** Two kinds of readers can: a scan or multi-lock `Snapshot.get` started before the flush ended, and a snapshot that was taken before the cycle of that memtable ended. A snapshot from the first `1/16` of the next cycle needs it only while such a scan of its own is open. Without one, it no longer expires because of that memtable.
  - **A pin counts the scans that read the older memtable.** `Scan` takes its share, its point and its tables under one lock, so no flush can come in between. After the last of those scans is closed, the snapshot no longer keeps the memtable. The next record of the store frees it if nothing else needs it. Otherwise that record tells `Env` which snapshot is now the newest that keeps it, so that the oldest snapshots of all stores still go first.
  - **Such a memtable counts as one that only snapshots need.** If it exceeds a limit, the snapshot expires, and its scans with it.
  - **A snapshot from before the end of a cycle stays as it is.** The tables also have writes from after its LSN, so it keeps the memtable of its own cycle.
  - **The snapshot now keeps the flushed tables instead,** so their files count against `snapshot_disk_bytes_max` once compaction has replaced them. The tests are in [`snapshot_tests.blood`](../engine/tests/snapshot_tests.blood).

### Pool 3: Per-Store Work Buffers and Bounded Oversize Budget

A compaction or flush `Job` keeps its state across slices (two open blocks, a table in progress, and key hashes). Without a helper thread, a store advances that job inside `apply` across many records, and today each store has at most one helper of its own—there is no shared worker scheduler. Sharing fewer work-buffer sets than open stores would let an idle store with an open job block active stores.

- **One small reusable work-buffer set per store (~4 MiB typical):** reserved at `open`, reused across flushes and compactions (run-reader block buffers, table/block builder buffers, key hashes, flush slice, merge scratch).
- **Single-key operand streaming:** a flush must stop within one key when a slice fills and carry one merged entry forward, instead of copying all versions of one hot key into memory at once.
- **Bounded node oversize budget for rare >1 MiB records:**
  - When a flush or compaction reads or builds a record or block larger than 1 MiB (up to `record_bytes_max`), it checks out temporary extra capacity from `Env`'s bounded `oversize_bytes_max` budget (sized for 1–2 simultaneous max-record jobs) and releases or shrinks it back as soon as that step completes.
  - **Why waiting for the oversize budget always ends:** (1) requests enter a FIFO queue; (2) a store acquires at most one oversize checkout at a time, only for a single bounded step whose inputs are already in memory or on disk; (3) no holder of an oversize checkout ever waits on another store, on the slab pool, on the scan pool, or on a second oversize checkout; and (4) `defer` releases the checkout on every return and error, and the host calls `Env.release_oversize` when a store traps. Because the wait graph has no cycles and every holder finishes a bounded step, waiting always terminates.

- **As built in Step 5, part 1** ([`engine/job.blood`](../engine/job.blood)). A store makes one set of `WorkBuffers` when it opens. The set goes from each flush to the two halves of compaction after it, and on to the next flush. It holds the table builder with its compressor and key hashes, and the two lists that a flush copies entries to. The buffers grow at first use. The store does not reserve them at `open` yet.
  - **A buffer that a rare large record made too big is freed after its use.** For what only a block needs, that is when the block ends, because a store without records can wait in the middle of a table for a long time. Most buffers keep 1 MiB at most. The one for finished blocks keeps 1 MiB more than half of `table_bytes_target`, because it grows that far for ordinary tables. *Measured* with the default configuration, a store keeps 5.0 MiB after an ordinary flush, not the 4 MiB proposed above.
  - **A flush stops within a key when a slice is full.** It combines the versions it copied outside the lock, keeps the result, and goes on with the next version in the next slice. So a slice copies at most 256 KiB and one entry, however many versions a key has. Once the last version is in, the result goes straight into the table, not into a list with the next keys, which can hold another large entry. The search for the first version that counts stops too, after 4,096 versions.
  - **A flush remembers its place in the tree, not a key and an LSN.** One record can write a key more than once, so several versions can share an LSN. The memtable of a finished cycle takes no more writes, so the place stays valid.
  - **Tables and roots are the same as before.** [`flush_stream_tests.blood`](../engine/tests/flush_stream_tests.blood) slices the same log in 13 ways, and compares the roots with those of the engine before this change. [`job_tests.blood`](../engine/job_tests.blood) checks the slices and what the buffers keep.
  - **The store allocates less.** *Measured* by the ratchet for several cycles in [`allocation_tests.blood`](../engine/tests/allocation_tests.blood): 3,735 allocations instead of 4,949, and 4.6 instead of 6.2 MB. On 260 MiB of random records in memory, the files are identical, peak memory is 91 instead of 98 MiB, and the longest ordinary `apply` takes 0.6 instead of 1.2 ms (medians of 5 runs).
  - **What still allocates:** the blocks that `RunReader` reads, the filter of each new table, the tail that each table keeps, and the entries that compaction merges. Part 4 changed the first of these, and added a budget for large records.
- **As built in Step 5, part 4** ([`engine/oversize.blood`](../engine/oversize.blood)). All stores of an `Env` share `oversize_bytes_max` bytes for work on blocks and entries of more than 1 MiB.
  - **A step takes a turn for the sum of its large buffers.** The steps are reading a block, unpacking it, merging one key, combining one slice of a flush, and ending a table. A block counts with its restarts, and compressed at its worst. A buffer of 1 MiB or less counts for nothing. So ordinary records take no lock here.
  - **Whoever came first goes first.** A small request does not overtake a large one that waits. A step that needs more than the whole budget waits until nobody else has a turn, and then runs alone. In both cases the turn counts for at most the budget, so `EnvStats.oversize_bytes_in_use` never exceeds it.
  - **A store holds no lock while it waits or has a turn.** It has one turn at a time: only a flush or a compaction takes any, and either the writer or the helper has that. The store waits for nothing but the disk until the turn ends. All places in the queue and their semaphores are made in advance, so a turn allocates nothing.
  - **A store that traps in a large step holds up nobody.** A trap skips `defer`, so the turn would last until `Env.reclaim`, which must wait until every thread has left the store. So the host calls `Env.release_oversize` at once. It ends only that turn. The store keeps its reservation, and a thread that still waits keeps its place. The Rust crate does this in the call that trapped, on the writer's thread or the helper's. [`env.rs`](../rust/tests/env.rs) stops a store on each of them, keeps it open, and lets another one write large records. C has `xf_env_release_oversize`.
  - **`Store.close` and `Env.reclaim` end a turn too,** in either order, and as often as the host likes. `Env.reclaim` wants no thread to be in a call on the store. If one waits for a turn anyway, it wakes up and goes on without one, and its place is free again after that.
  - **The default for one store has room for its largest single step:** `7 * (record_bytes_max + block_bytes_target)`, about 29 MB with the default configuration. That is two entries, what they come to, and the block that this ends, which is there three times: as it is, compressed, and unpacked again for a check. The seventh part covers a slice of a flush, restarts, and what does not compress. The least is 1 MiB. The budget cannot change while the `Env` exists.
  - **The budget is not a limit on all memory for large records.** It does not count spare room in buffers. It does not count what a store has between steps: at most two blocks that compaction reads, a block that waits to be unpacked, the entries of a block that has not ended, finished blocks that wait to be written, and entries that a flush has just copied. It does not count copies of large keys, what `get` and scans read, or blocks that a store reads while it opens. A step that runs alone can also use more than the budget.
  - **Compaction reuses the memory of the blocks it reads.** The two readers get their buffers from `WorkBuffers`, and give them back at the end. After the last entry of a block, a buffer of more than 1 MiB is freed.
  - **Tables and roots are the same as before.** [`oversize_store_tests.blood`](../engine/tests/oversize_store_tests.blood) runs three stores with records of more than 1 MiB on a budget of 1.5 MB, and compares every root with those of the same stores alone. [`oversize_tests.blood`](../engine/oversize_tests.blood) checks the order and the limit.
  - **The store allocates less.** *Measured* with [`compare.sh`](../trial/soak/compare.sh) on 47,000 records without a helper: 25.7 instead of 45.6 million allocations, and 30.2 instead of 38.2 GB in all. The ratchet above has tiny blocks and shows less: 3,515 allocations instead of 3,735, and as many bytes as before. On 260 MiB of random records in memory, times and peak memory stay the same.
  - **What still allocates:** each packed block that is read from a file, the copy of its lowest key, the filter and the tail of each new table, and the entries that compaction merges.

### Pool 4: Reserved Writer Scan Slot and Shared Reader Scan Pool

- **1 reserved scan slot per store for the writer thread:** a host may read or scan while applying records; 32 forgotten reader scans on other threads must never block `apply` on every store.
- **Shared reader scan pool (`scans_max`, default 32, ~700 KiB per slot):** concurrent reader scans check out a slot and return it on `Scan.close`. If all shared slots are busy, `scan` fails loudly with `TooBusy` (retryable; `apply` is unaffected).
- **`get` and keys with very many operands:** `get` writes into a caller buffer (or lends in place) and copies memtable entries directly under `ReadHandle`. A key with tens of thousands of merge operands must **never** copy megabytes of raw operands into a fixed read buffer at once: reads fold operands incrementally (bounded by one slice of operands + running accumulator, which is bounded by `record_bytes_max` under the operator laws) so hot merge keys stay readable inside a bounded read budget.
- **As built in Step 5, part 2** ([`engine/lookup.blood`](../engine/lookup.blood), [`engine/memtable_read.blood`](../engine/memtable_read.blood)). `Store.get`, `Snapshot.get` and scans in both directions copy a key with many operands in slices, each under its own lock.
  - **The limit for one key in one memtable** is a slice: 256 KiB of entries (header, key and body of each) or 4,096 versions, whichever comes first. A slice always has one version, however large.
  - **The limit for one lock is higher.** A scan copies keys until it has passed 256 KiB of writes, or `bytes_max` if that is less, and then finishes the slice that it is in. So, in bytes, it copies less than two slices, or less than one and a single larger version. The first lock of a `get` copies one slice from each memtable that the snapshot reads, and there are two at most. Each later lock that continues a cut key copies one slice of one memtable; a new scan refill follows the two-slice bound above.
  - **Slices go from the newest to the oldest,** and the versions within each from the oldest to the newest. The operators run between the locks. This gives the same result because `combine` is associative.
  - **A read goes on from an entry, not from a place in the tree.** A write can split the leaf between two locks, but an entry never moves in its slab. A search by key and by the size of all versions so far finds its place again. That size differs even between versions that share an LSN, so the search never walks through them.
  - **What a read holds between two locks** is the header of the entry that it goes on from, which is on the stack. A scan also keeps the 4-byte position of an entry for each memtable, not a copy of the key. A `get` can hold the first slice of the older memtable while it goes through the newer one.
  - **What the operators return is not part of these limits.** By [their laws](DESIGN.md#merge-operators-and-filters) a result with its key is at most as large as a record may be (`record_bytes_max`). While two results are combined, both and the new one are in memory. None of that happens under the lock.
  - **Nearly every key still takes one lock.** Only a `get` that needs more holds on to the older memtable, as an open scan does, so that a flush that ends in between cannot take it away. Each lock checks again that the snapshot has not expired.
  - **A scan frees the memory of an entry of more than 1 MiB** once it has passed it.
  - **It costs ordinary reads nothing.** *Measured* with `trial cost`, a `get` that merges 64 operands takes 2.4 instead of 3.3 µs, because the steps through the tree are always inlined now. A `get` of one version takes 0.44 instead of 0.46 µs. Scans and allocations stay the same.
  - **What is left:** no budget counts these slices or the merged entries of reads, and `get` still allocates its result.
- **As built in Step 5, part 3** ([`engine/env.blood`](../engine/env.blood), [`engine/snapshot.blood`](../engine/snapshot.blood)). Each store reserves one scan slot for its own writer.
  - **The writer's slot is separate from the shared pool.** A writer snapshot's scan uses the store's reserved slot if it is free; a second simultaneous writer scan falls back to the shared reader pool. `Reader.snapshot` and `Snapshot.share` never take the writer's slot.
  - **The shared reader pool** has `scans_max` slots (default 32, at most 65,536; zero refuses every reader scan). `EnvStats.scans_open` counts the shared slots in use, not the reserved writer slots.
  - **A scan takes a slot before its store's `ReadState` lock, and returns it after releasing its pin, outside that lock.** If the store is closed or the snapshot expired, the slot is returned and `SnapshotTooOld` is reported, never `TooBusy`. Nothing allocates under the lock of `Env`.
  - **`Store.close` and `Env.reclaim` release the store's scan slots at once.** A trapped store never holds slots from healthy peers. C and Rust expose `XF_TOO_BUSY` and `Error::TooBusy`, plus `scans_max` and `EnvStats.scans_open`.
  - **What still allocates:** no budget counts what reads slice or merge, and `get` still allocates its result.

### Pool 5: Accounted Table Metadata Budget and Shared Table Sets

Table indexes and Bloom filters grow with total data on disk: **~20 MiB per GiB** of uncompressed entries at ~130-byte entries, rising to **~100 MiB per GiB** for 13-byte entries (Bloom filters alone). During a cycle, **both old and new tables** exist together, and snapshots keep old tables alive—the metadata budget must count all of them.

Deep-copying `TableSet` seven times per cycle also adds a pause that grows with table count (*measured* on devbox, 40-byte keys):

| tables | store size (approx.) | allocations per copy | time per copy |
|---:|---:|---:|---:|
| 1,000 | 8 GiB | 2,002 | 0.03–0.1 ms |
| 12,800 | 100 GiB | 25,602 | 0.5–1.3 ms |
| 75,000 | 600 GiB | 150,002 | **7–11 ms** |

- **Two designs to compare for shared table sets (Step 1):**
  - **Design 1 (simpler — recommended to test first):** share one immutable `TableSet` behind reference counting and copy only the 1–2 levels that change in a flush or half-compaction, with one contiguous index buffer for each table (done) instead of ~500 per-block lowest-key allocations. Keeps `TableSet` and `Manifest` interfaces simple.
  - **Design 2:** replace `TableSet`'s vectors of `TableInfo` with 4-byte IDs into a shared table-record table (turns a 75,000-table copy into one 300 KiB copy, but changes `TableSet`'s public fields, `Manifest`, and cross-thread ownership).
- **Admission and escalating relief (do NOT stop a store on first pressure):**
  - Stopping a store immediately when metadata hits its cap causes correlated cluster-wide stops at the same LSN on equally sized nodes—and replay stops them at the same record again, or lets a noisy neighbor knock down a healthy replica.
  - Instead, escalate in order:
    1. **Warn early** (operator gauge at e.g. 80%) and **refuse new `open`/`import` with `MemoryFull`**.
    2. **Shrink the shared block cache**, shifting node memory from cache into metadata headroom.
    3. **Expire snapshots keeping old tables** (`SnapshotTooOld`).
    4. **Refuse the incoming `apply` with a retryable `MemoryFull` error**, leaving the store open for reads so the operator can resize `Env` or move a partition off the node.
    5. **Stop the store only as a last resort** (if an already-accepted flush or compaction cannot finish after steps 2–3).
- **As built in Step 5, part 5** ([`engine/metadata.blood`](../engine/metadata.blood), [`engine/env.blood`](../engine/env.blood)). `EnvConfig.metadata_bytes_max` is one budget for the tables of all stores in an `Env`.
  - **What counts:** the index, filter and footer of every table that a store holds in memory, 8 bytes for each of their blocks, the first and last key of each table, and each list of tables once. A store holds the tables of its visible state, of its two roots, of its snapshots and exports, and of the first half of a cycle while the second reads them. Each change is counted at once, and `Store.close` and `Env.reclaim` take the store's part away.
  - **What does not count:** the outputs of a flush or compaction before they are handed over, the writer's own copy of the lists, spare room in buffers, and what `Map` needs. After `Env.reclaim`, the tables of a trapped store no longer count, but their memory stays in use until the host has released the last handle on that store, or for good if it lost one.
  - **A warning at 80%.** `EnvStats` has `metadata_bytes` and `metadata_bytes_max`. From four fifths of the budget on, no store is let in beside others. One that is alone may use all of it. The cache lends nothing for this.
  - **A store counts from before it reads its first table.** The manifest gives the size of each index and both keys of each table, so `Store.open` first makes room for that much. If there is none, it reads nothing. So stores that open at the same time do not all take the same room, and `EnvStats` shows a store that still opens. The manifest does not give the number of blocks, and each takes 8 bytes more. So the store adds those of a table as soon as it has read it, before it reads the next one. If they do not fit, the store is refused, and all that it counted is free again, as after any other failure. So while stores open, at most the 8 bytes for each block of one table per store are not counted yet, and only until the store has added them. Memtables are still reserved last.
  - **A trap while a store opens loses that room.** The host does not know the store yet, so it cannot call `Env.reclaim`. What the store counted for its tables, and its place among the open stores, stay taken until the `Env` goes. Its memtables are not reserved yet.
  - **A refused `open` changes no store file. A refused `create` or `import` nearly always makes none.** They ask `Env.has_room` before they make a directory, but reserve nothing then. If other stores take the room in between, or somebody lowers the budget, the store is refused later. The same goes for an `import` that lacks only the 8 bytes for each block. By then there is a directory. `create` leaves it with only its lock file, as an unfinished `create` does. An `import` has copied the tables, and leaves them marked as unfinished. In both cases the next `create` or `import` of the same path clears that away (rules 8 and 16 of [FAULTS.md](FAULTS.md)).
  - **Then the cache gives way.** It loses exactly what the tables take beyond their budget, and has it back when they go. `Env.resize_cache` sets what it would have without that. So blocks and tables together stay within the sum of both budgets, until the cache has nothing left. `EnvStats.cache_bytes_max` is what the cache may take now.
  - **Then snapshots expire, each store's own.** A store drops old tables when a cycle or a flush ends, when a root is published, and before a record while tables take too much. If they still take more than their budget and the cache can give, it also lets go of its own snapshots that keep old tables. The oldest goes first, and it stops once there is enough room or none of them keeps a table. It does not ask whether another store has an older one. So a snapshot can expire while an older one of another store stays, until that store does the same. No store ever takes the lock of another. **Snapshots that keep memtables follow another rule:** `Env` compares their ages across stores with its watermark, so the oldest of all goes first (see [Pool 2](#pool-2-reserved-memtable-slabs-and-elastic-snapshot-pool)).
  - **Then `apply` fails with `MemoryFull`.** It does so only if the tables still take too much after the store has let go of its own snapshots like that. The record is then not applied: the applied LSN, the keys and the values are as before, so the same record can be applied again, with the same roots. What was done to make room stays done. The cache can be smaller, and snapshots can have expired. `disk/` also publishes a root that waits, because the tables of the root before it can then go, and that moves the durable LSN forward. Reads, snapshots, exports and `publish` go on.
  - **Nothing stops a store, unlike step 5 of the proposal.** Work that was accepted goes on to its end. Its new tables count only once they are handed over, so the total can pass the budget by as much as they take. The next record is then refused.
  - **`EnvConfig.for_store` sets no limit.** The settings of a store do not say how much data it will hold, and a guess that is too low would refuse records later. So a store with an `Env` of its own never refuses one for this reason. A host that wants a limit must set one.
  - **What the operator has to know:**
    - A store that is refused does not compact, unless a helper has the work. So it does not get out of this by itself. Another store has to let go of tables, or the budget has to grow with `Env.resize_metadata`.
    - A store that has grown into the cache's memory does not fit when it is opened again. After a restart, the same stores may need a larger budget than before, also because the last ones find four fifths in use.
    - An idle store keeps its snapshots, and their tables, until its next record or its close.
- **Future escape hatch (Step 7):** for nodes holding hundreds of GiB, read cold table indexes through the shared block cache.

---

## 4. Fault Containment, Lock Order, and Memory Hygiene

Today a Blood trap stops one store and leaks only that store's memory. Sharing pools in `Env` introduces two hazards that must be ruled out by design:

1. **Reclaim by store (`StoreId`):** `Env` tags every slab, scan slot, oversize checkout, and reservation with its owning `StoreId`. When a store closes—or drops after a trap or host operator panic—`Env.reclaim(store_id)` returns all of that store's shared resources, and `Env.release_oversize(store_id)` ends its large step before that, so one trapped store never leaks capacity from healthy peers.
2. **Hold no `Env` lock while running code that can trap:** `FixedBuf` bounds assertions, user `Operators`, and complex logic must never execute while holding an `Env` mutex. Critical sections under `Env`'s lock perform only small, infallible bookkeeping (popping/pushing slab IDs, updating counters); all validation and assertions run *outside* the `Env` lock so a trap inside one store cannot poison `Env` for every other store.
3. **Strict lock order (`Env` before `Store`, never `Store A` → `Store B`).** As built, nobody holds two of them at once:
   - `apply` draws slabs or checks out buffers from `Env` **before** acquiring the store's own `ReadHandle` lock.
   - Expiring another store's snapshot never takes Store B's lock while holding Store A's lock or `Env`'s lock: `Env` advances a shared expiry watermark (or releases its lock before notifying Store B), and Store B drops its expired snapshots on its own turn.
4. **Zeroing reused slabs ([STYLE.md](STYLE.md#memory)):** whenever `Env` moves a slab from Store A back to the pool and hands it to a different Store B, it zeroes the slab's used bytes first so stale keys or values from one store can never leak into another or break determinism. Within the same store, sequential arena writes overwrite before reading.

---

## 5. What Happens When Any Limit Is Reached

Every limit has one explicit outcome. **No local limit may ever change what a record writes or when a cycle ends.**

| limit reached | who sees it | what `xf` does | changes root hash? |
|---|---|---|---|
| Record exceeds `record_bytes_max` | Every replica alike | `RecordTooLarge`; caller applies empty batch at same LSN | No |
| Cycle reaches `memtable_bytes_max` or `cycle_records_max` | Every replica alike | Cycle ends deterministically | Deterministic |
| Memtable reservation unavailable on `open` / `import` | Caller of `open` / `import` | Fails loudly with `MemoryFull` before admitting store | No |
| Active/flushing memtable needs a slab during `apply` | Nobody | Always succeeds from the store's `open`-time reservation | No |
| Elastic snapshot slab pool full | Local readers | Expires oldest snapshot-pinned memtables (`SnapshotTooOld`) | No |
| Block cache full | Nobody | Evicts S3-FIFO blocks | No |
| Reader scan pool full | Caller of reader `scan` | Fails loudly with `TooBusy` (writer's reserved slot unaffected) | No |
| Oversize work buffer budget busy | Store helper / `apply` | Waits in FIFO queue. That ends once the stores ahead finish their steps, or trap and the host calls `Env.release_oversize` | No |
| Metadata budget full on `create` / `open` / `import`, or four fifths used by other stores | Caller | Fails loudly with `MemoryFull` before admitting store | No |
| Metadata budget full on a running store | That store's writer | 1. Shrinks shared cache.<br>2. Expires that store's own snapshots pinning old tables, oldest first.<br>3. Returns retryable `MemoryFull` on `apply` (reads stay open). It never stops the store. | No |
| OS lacks memory at `Env` boot (`prefault: true`) | Node boot | Fails at boot, before it serves traffic. Covers the slabs of both budgets, but not what snapshots of idle stores keep beyond them. | No |

### Dynamic runtime reconfiguration

Because `Env` owns the shared pools—and none of them affect stored bytes—an operator could resize them at runtime without restarting the node. As built, `cache_bytes_max` can change with `Env.resize_cache`, and `metadata_bytes_max` with `Env.resize_metadata`. The snapshot slab budget, `scans_max` and `oversize_bytes_max` are set when the `Env` is created.

---

## 6. Estimated Node Memory (24 Stores on a 24 GiB Node)

**These proposed figures are *estimates*, not a hard process ceiling.** They omit `TableSet` copies held by open snapshots, compaction job plans, Rust's `Transaction` and encoding buffers, and exact allocator slack.

For 24 stores on the Restate workload (~1.1 GiB on disk per store, 24 GiB cgroup limit including Linux page cache). In the first column, the total (6.2 GiB) is *measured* with 24 stores; the rows are one *measured* store times 24 (adding to 5.6 GiB, leaving 0.6 GiB unexplained: see [FINDINGS.md](../compare/FINDINGS.md#what-the-memory-is)). All figures in `MiB` / `GiB` (`1024`-based):

| component (24 stores combined) | `09c47fe`, before Step 2 | `Env` typical (*estimate*) | `Env` reserved / cap (*estimate*) |
|---|---:|---:|---:|
| Active + flushing memtables (1 MiB slabs) | ~1,330 MiB | ~700–1,050 MiB | **~1.0 GiB** (Option B) / **~3.2 GiB** (Option A) |
| Elastic snapshot slab pool | *(in memtables)* | 0–256 MiB | **256 MiB** |
| Shared sharded block cache | ~1,900 MiB | 768 MiB | **768 MiB** |
| Per-store work buffers (24 × 4 MiB) + oversize pool | *(in allocator)* | ~96 MiB | **192 MiB** (96 MiB + 96 MiB oversize) |
| Scan slots (24 reserved + 32 shared) | *(in allocator)* | ~22 MiB | **~40 MiB** |
| Table indexes, filters, manifests (24 stores) | ~1,075 MiB | ~960 MiB | **1,280 MiB** (admission cap) |
| Allocator slack / fragmentation (*estimate*) | ~1,400 MiB | ~150 MiB | ~200 MiB *(unbounded by `Env`)* |
| **Estimated `xf` process RSS** | **~6.2 GiB** *(unbounded on tiny keys)* | **~2.7–3.3 GiB** | **~3.5 GiB** (B) / **~5.7 GiB** (A) *(plus omitted items above)* |

Why this matters:
- Cutting typical 24-store RSS from **6.2 GiB** to **~2.7–3.3 GiB** matches RocksDB (2.9–3.1 GiB) and returns **~3 GiB** to Linux's page cache. On 24-store EBS, `xf` jumped from **91,000 rec/s** (24 GiB cgroup) to **133,000 rec/s** (64 GiB) with more memory; returning ~3 GiB raises the share of the 26 GiB working set that fits in page cache from ~70% to ~80%.

---

## 7. What Blood 0.0.23 Can and Cannot Do

Checked with Blood 0.0.23:

| Blood 0.0.23 behavior | Design consequence |
|---|---|
| No custom allocator parameter on `Vec` or `Map`. | Each slab is one `Vec<u8>` indexed by offsets—zero `unsafe` code needed in `engine/`. |
| `provide { std.mem.Arena }` cannot outlive its block. | Does not fit memtables or pools that outlive a call. |
| `Vec.push` grows silently past initial capacity. | Wrap `Vec<u8>` in a small checked `FixedBuf` that asserts its ceiling outside `Env` locks. |
| `Map` **may allocate** even at steady size (3 allocs in one 100k-replacement probe, 0 in another). `VecDeque` allocated 0. | The sharded cache uses fixed-size open-addressed tables per shard rather than `Map`. |
| No built-in partial page return in `std`. | Optional `madvise(MADV_DONTNEED)` lives behind a 5-line `extern service` in `disk/` (beside `SyncCall`), never in `engine/`. |
| `std.perf.heap_allocs()` counts per thread. | Allocation tests check both writer and helper threads. |
| `@budget(max_heap_allocs: 0)` traps at the exact allocating line. | Pinpoints regressions immediately in `allocation_tests.blood`. |
| `blood profile --alloc` lists functions with a **direct** allocator call after inlining. | Catches new direct callers across unreachable branches, but misses indirect callers (for example, `Memtable.find` allocates indirectly and is not in `gate/allocating.tsv`). |

---

## 8. Verification: Proving Memory Stays Bounded

1. **Per-call allocation AND byte ratchets in simulation:** counting allocations alone does not bound bytes (one 100 MiB allocation is 1 allocation). Check both `heap_allocs()` and allocated bytes around `apply`, `Loan.advance`, `get`, and `Scan.visit` on writer and helper threads, covering 4-byte keys, rising keys, max-size records, single-key merge storms (60k operands), and snapshot storms.
2. **Hot-path `@budget(max_heap_allocs: 0)`** in [`engine/tests/allocation_tests.blood`](../engine/tests/allocation_tests.blood) (a record with one write already takes none).
3. **Static direct-allocator allowlist in `gate/`:** [`gate/allocating.tsv`](../gate/allocating.tsv) (`gate/run.sh allocs`) already blocks any new `engine/` function with a direct allocator call; shrink the list as Steps 1–5 land.
4. **Exhaustion, trap-reclaim, and lock-order fault tests:** drive every pool to 100% and assert loud typed errors (`MemoryFull`, `TooBusy`, `SnapshotTooOld`) with zero root divergence; trap one store and assert `Env.reclaim(store_id)` restores 100% of its shared resources while sibling stores keep running; test slab zeroing across stores.
5. **Planted bug checks:** mutants that bypass `FixedBuf` bounds, skip metadata admission, or forget `Env.reclaim` must fail the test suite.

---

## 9. Order of Work

One unified sequence—each step is useful on its own and changes **no stored bytes** through Step 5:

| step | work | changes roots? | what it gives |
|---:|---|:---:|---|
| 0 | **Done:** allocation ratchets in `engine/tests/allocation_tests.blood` and `gate/allocating.tsv` (`gate/run.sh allocs`). Extend with allocated-byte checks and a 75,000-table `measure` run. | no | Stops regressions immediately and measures large-store pauses. |
| 1 | **Single-buffer table indexes: done.** A table keeps its tail as it is in the file, instead of ~500 per-block lowest keys. **Shared immutable table sets: done,** with copy-on-write levels (Design 1). | no | The indexes no longer fragment the allocator, which made a process grow by ~150 MiB an hour. Shared sets kill the 7–11 ms / 150,002-allocation copy pause at 75,000 tables. |
| 2 | **Done, for each store on its own:** the arena B+ tree memtable. 1 MiB slabs with spanning bodies and long-key inline prefixes, keeping 9-byte cycle counting (Option A) so roots stay bit-for-bit what they were. Each store has its own `SlabPool` until Step 3 puts one in `Env`. | no | Fixes the one limit that was broken (**746 MiB** for 32 MiB), 2×s memtable writes, drops `retired`/`shrink`/fences. |
| 3 | **Done: Introduce `Env` across `engine/`, `disk/`, `embed/`, and `rust/`,** with `open`/`import` memtable reservations, `StoreId` trap reclamation, slab zeroing, and the **shared sharded S3-FIFO block cache** (variable-size blocks). | no | Enforces hard node memtable admission, isolates trapped stores, lets one smaller cache follow busy stores, and lifts 24-store EBS. |
| 4 | **Done: release older frozen memtables from snapshots at `1/16`** ([`engine/table_runs.blood`](../engine/table_runs.blood)), keeping them alive for any already-open `Scan` until that scan closes. | no | Drops the previous frozen memtable for snapshots taken in `[0, 1/16)` once the flush publishes, unless an open scan or multi-lock `Snapshot.get` still reads it. |
| 5 | **Done: reused buffers for writing and reading tables, flushes that stop within a key, and the bounded oversize budget** ([as built](#pool-3-per-store-work-buffers-and-bounded-oversize-budget)); **`get` and scans that stop within a key, and scan slots (1 reserved per store + shared reader pool)** ([as built](#pool-4-reserved-writer-scan-slot-and-shared-reader-scan-pool)). **One budget for table metadata, which borrows from the cache** ([as built](#pool-5-accounted-table-metadata-budget-and-shared-table-sets)). | no | Limits for all five pools that fail loudly. The as-built notes say what no budget counts. |
| 6 | **Next format version:** separate 26-byte memtable cycle cost (Option B) + cut table blocks *before* overfilling `block_bytes_target` (unlocking fixed-slot cache evaluation). | **yes** | Cuts per-store memtable reservation from ~138 MiB to ~42 MiB and eliminates oversized-block cache misses. |
| 7 | **Optional (100+ GiB stores):** read cold table indexes through the shared block cache. | maybe | Decouples RAM from total disk size. |

**Measure every step** on `trial cost`, `trial measure`, and `compare/` (1 store and 24 stores, NVMe and EBS). Any step that regresses `compare/` throughput by more than 2% or raises 24-store RSS requires an explicit decision before landing.

---

## 10. Decisions Resolved

- **Slab size:** **1 MiB** (or less), with bodies and rare long keys spanning slabs.
- **Prefault:** **off by default**, opt-in (`prefault: true`) for strict appliances.
- **Checkpoint advisory:** **dropped** as a memory-relief mechanism (violates determinism across nodes and multiplies write amp to 25×); expose a **quiet-store memtable byte gauge** instead.
- **Metadata full on a running store:** **escalating relief** (warn + refuse `open`/`import` → shrink cache → expire snapshots → retryable `MemoryFull` on `apply` keeping reads open). As built, it never stops a store.
- **Memtable cycle cost (Option A → Option B):** Step 2 shipped under **Option A** (no format change, roots bit-for-bit as before), and flip to **Option B** (separate 26-byte cycle cost; ~42 MiB/store, ~1.0 GiB for 24 stores) in the next format version (Step 6).
