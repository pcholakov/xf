# Bounded Node Memory: A Proposal

**Status: a proposal for review. Only the allocation ratchets of Step 1 are built: tests and a gate check. 0.0.1 does not change.**

`xf` puts **correctness first, availability second, and steady, predictable performance ahead of peak throughput**—we never trade consistent latency and sustained throughput for bursty peak numbers. This proposal defines the memory management model that lets an operator size a server node once and sleep at night: **no workload—tiny keys, scan storms, long snapshots, or opening too many partitions—may silently grow memory past the configured budget and OOM-kill the node.** When a budget fills, `xf` evicts, backpressures, or **fails loudly** instead of guessing that one more allocation is probably fine.

Words in *italics* such as *measured*, *calculated*, and *estimate* show where each figure comes from. [DESIGN.md](DESIGN.md) explains cycles, memtables, levels, and roots. All store limits named here live in [`engine/config.blood`](../engine/config.blood).

---

## 1. The Philosophy: Node-Scoped Hard Budgets, Never Silent Growth

An earlier draft tried to pre-allocate all worst-case memory statically inside each `Store`. That works for a standalone fixed-schema database that owns one machine, but fights an embedded, multi-partition, variable-size store:

- **Operators size nodes, not isolated partitions.** Pre-allocating worst-case memory per store multiplies worst-case buffers by partition count (`24 × 608 MiB = 14.6 GiB` reserved) and penalizes quiet partitions, while still failing to enforce one ceiling across all stores in a process.
- **Variable-size records break rigid per-store pools.** A 4 MiB max record forces 84 MiB of worst-case compaction buffers per store when steady-state work uses ~4 MiB.

Instead, `xf` lifts memory ownership one level up—from each `Store` to a shared **node `Env`** configured at boot (and optionally resized at runtime):

1. **Explicit `Env` budgets, never a hidden global.** An `Env` is a value, not a process singleton. A host can place every store in one shared `Env` or create separate `Env`s for distinct workloads in the same process—for example, isolating latency-sensitive replicated partitions from a bulk or local metadata subsystem so one cannot evict the other's cache or steal its slabs. Either way, total memory is the exact sum of the configured `Env` budgets, divided into five accounted pools:
   - **Shared block cache** (fixed byte cap, sharded S3-FIFO).
   - **Shared memtable and snapshot slab pool** (uniform slabs drawn on demand and returned in O(1) on flush).
   - **Shared worker buffer pool** (sized to `max_workers`—CPU/helper concurrency—not partition count).
   - **Shared read and scan pool** (sized to `max_concurrent_scans`, not partition count).
   - **Accounted table metadata budget** (indexes and Bloom filters, ~20 MiB per GiB of entries before compression, admitted explicitly on `open`/`import` and compaction).
2. **Pre-allocate what the node spec fixes; pool in uniform slabs across partitions.** In practice, operators pick a node's partition density alongside its memory budget and colocated components rather than letting partitions fluctuate at random. Pre-allocating the block cache, worker buffers, scan slots, and slab pool at boot (sized to planned partition count and concurrency) gives zero runtime allocation surprise, while sharing them through `Env` avoids multiplying worst-case spikes across every store. Loud admission failure (`MemoryFull` on `open`/`import`) then acts as a guardrail during failover storms or misconfiguration so an overloaded cluster cannot OOM-kill healthy partitions already running on the node.
3. **Account *real* bytes, never optimistic logical bytes.** Three *measurements* prove why logical-byte limits and naive heap layouts fail under stress:
   - **Today's memtable memory is unbounded in practice.** `Config.memtable_bytes_max` (32 MiB) counts 9 header bytes per entry. With 4-byte keys and empty values, one "32 MiB" `BTreeMap` memtable took **746 MiB** and **951 ms** to free (spread over later records today, so no single record waits that long). In a contiguous arena B+ tree, the same entries take **65 MiB** and reset in O(1).
   - **Arena memtables are also twice as fast.** On the recorded Restate workload, writes to a prototype arena B+ tree take half the time (`240 ns` vs. `484 ns`) and half the memory (`36 MiB` vs. `67 MiB`).
   - **Copying table lists creates pauses that scale with store size.** Today the engine clones `TableSet` (including every table's owned first/last key) seven times per cycle. At 75,000 tables (~600 GiB), one copy makes 150,002 allocations and pauses for **7–11 ms** on a single record.
4. **Local memory pressure never changes stored bytes.** Unlike RocksDB, `xf` never ends a cycle or flushes a memtable early because local node memory is full—doing so would diverge replicas. When a node pool fills, `xf` only takes actions that preserve byte-identical roots across replicas.
5. **Fail loudly at every ceiling.** If a pool cannot free space by eviction, snapshot expiry, or waiting for an in-flight flush, `xf` returns a typed error (`TooBusy`, `SnapshotTooOld`, or `MemoryFull`) rather than allocating past the node budget.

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

| allocation today | module | bounded by | proposed home in `Env` |
|---|---|---|---|
| Key and body copies per write | `store.blood` (`Batch.record`) | `record_bytes_max` | Written straight into active memtable slab |
| BTreeMap nodes, version lists, fences | `memtable.blood` | Up to 4.2M writes/cycle | Arena B+ tree inside memtable slabs |
| Snapshot-pinned & retired memtables | `read_state.blood` | `snapshot_memory_bytes_max` | Node slab pool (O(1) return on release) |
| Flush chunks & merged entries | `job.blood`, `entry_list.blood` | 256 KiB (or all operands of one key) | Worker buffer pool (bounded per worker) |
| Blocks read and unpacked | `run_reader.blood`, `table_files.blood` | 16 KiB + 1 entry | Worker / scan buffer pool |
| Table builder blocks, hashes, tail | `block.blood`, `table.blood` | `table_bytes_max` | Worker buffer pool (reused across tables) |
| Merge operator outputs | `entry.blood`, caller `Operators` | `older.len() + operand.len()` | Caller writes into provided buffer |
| Cached blocks, map, S3-FIFO queues | `cache.blood` | `cache_bytes_max` (+ allocator overhead) | Shared sharded S3-FIFO block cache |
| Scan bounds, chunks, batches | `snapshot.blood` | Unbounded open scans today | Shared scan pool (`max_concurrent_scans`) |
| `get` result buffers | `snapshot.blood` | One value | Written into caller buffer or lent in place |
| Table indexes and Bloom filters | `table.blood`, `filter.blood` | Store size (~20 MiB / GiB of entries) | **Accounted** against `Env` metadata budget (1 allocation per table) |
| Table lists, plans, manifests | `plan.blood`, `manifest.blood` | Number of tables | **Accounted** when tables/roots change |

---

## 3. The Five Pools of a Node `Env`

### Pool 1: Shared Sharded Block Cache

24 independent `xf` stores today hold 24 × 64 MiB caches (~1.5 GiB, plus 23% jemalloc rounding overhead: see [FINDINGS.md](../compare/FINDINGS.md#what-the-memory-is)). Moving to one **node-wide sharded S3-FIFO cache** fixes both 24 separately sized caches and multi-core contention. Stores hold different blocks, so sharing removes no duplicates: the memory saved comes from a smaller total, which follows the busy stores:

- **Sharded by `ContentId` prefix** (for example, 64 or 128 shards, each with its own lock and fixed byte cap). Sixteen cores reading 24 stores never bounce one hot mutex or `CachedBlock.uses` cache line ([STYLE.md](STYLE.md#performance-by-design)).
- **Always safe for determinism:** blocks are content-addressed by BLAKE3 hash, so sharing cached blocks across stores never changes a read result or root hash.
- **Variable vs. fixed slots:** normal blocks (~16 KiB) fit in fixed-size slots (17 KiB) with zero jemalloc waste once the next format ends blocks *before* overfilling them (Step 5). Before Step 5, either keep a bounded slab/two-class layout or test multi-KiB values in `compare/` so large values do not suffer a cache-miss cliff.

### Pool 2: Shared Memtable and Snapshot Slab Pool

Each memtable grows from **uniform slabs** (for example, **4 MiB** per slab. The largest valid entry does not quite fit: with its 16-byte header and one index node it takes up to 263 bytes more, so either the slab or the limit has to change) drawn from a single node-wide `SlabPool`:

- **Arena B+ tree layout:** entries append from the front of a slab (`lsn: u64`, lengths + kind `u64`, key, body—never moved); 256-byte cache-aligned B+ tree nodes grow from the back, storing 4-byte offsets sorted by `(key, age)`.
- **O(1) reset and zero fragmentation:** freeing a memtable returns its slab IDs to the pool's free stack in O(1). `retired`, incremental `shrink`, and backward-scan fences disappear.
- **Quiet partitions stay small:** a quiet partition holding 50 KiB takes **1 slab (4 MiB)** instead of 75–104 MiB. A busy partition draws slabs as its cycle fills (~9 slabs = 36 MiB on Restate's workload) and returns all of them when its flush finishes at `1/16` of the next cycle.
- **Measured prototype vs. today's `Memtable`** (devbox, 3 runs differing <5%, hash-verified identical):

| metric | Restate | random | tiny (4 B keys) |
|---|---:|---:|---:|
| Average entry size (`Entry.bytes_len`) | 133 B | 533 B | 13 B |
| Write latency: today / arena B+ tree | 484 / **240 ns** | 628 / **334 ns** | 1,537 / **457 ns** |
| Heap allocations per write: today / arena | 2.3 / **0** | 3.0 / **0** | 2.1 / **0** |
| Full 32 MiB memtable RSS: today / arena | 67 / **36 MiB** | 54 / **33 MiB** | 746 / **65 MiB** |
| Drop whole memtable: today / arena | 29 ms / **O(1)** | 16 ms / **O(1)** | 951 ms / **O(1)** |

- **Accounting options (A vs. B):** Today `Entry.bytes_len` counts 9 header bytes per entry, whereas the arena takes 16 entry bytes plus up to 10 B+ tree index bytes (~26 bytes).
  - **Option A (no format change):** keep 9-byte cycle counting; worst-case 4.2M empty entries draw up to 26 slabs (104 MiB), strictly capped by the node slab pool. Large entries waste space instead: *calculated*, entries just over 2 MiB fit one to a slab, so a full memtable takes about 16 slabs (64 MiB).
  - **Option B (next format version):** count the real 26 bytes in `Entry.bytes_len`, so tiny entries fit in 9 slabs (36 MiB). It does not remove the waste of large entries above.
- **Snapshots drop flushed memtables promptly:** a snapshot taken during `[0, 1/16)` before the prior cycle finishes flushing only needs the older frozen memtable until its flush table becomes visible. Switching `cycle_oldest` forward at `1/16` ensures every long snapshot pins at most **one** memtable (or zero if taken at a cycle boundary), never two.
- **Optional page return (`MADV_DONTNEED`):** on Linux, an operator can either pin the whole slab pool in RAM at boot (maximum latency predictability, zero page faults) or let `Env` release unused free slabs back to the kernel with `madvise(MADV_DONTNEED)` so idle memory feeds Linux's page cache.

### Pool 3: Shared Worker Buffer Pool (Flush and Compaction)

Today each store's flush/compaction allocates temporary buffers freely. Pre-allocating 84 MiB of worst-case 4 MiB-record buffers *per store* wastes 2.0 GiB across 24 stores when typical work uses ~4 MiB.

Instead, size work buffers to **`max_workers`** (actual background concurrency, e.g., 4–16 helper threads), not partition count:

- **One reusable buffer set per worker (~4–8 MiB steady state):** two run-reader block buffers, table/block builder buffers, key hashes, flush slice, and two merge scratch buffers—cleared and reused across jobs.
- **Rare large records (>1 MiB, up to `record_bytes_max`):** draw temporary extra capacity from a bounded node **oversize buffer budget** and release or shrink back after the job (like Rust's `BUFFER_KEPT_BYTES`), rather than reserving 84 MiB on every worker forever.
- **Single-key operand streaming:** a flush must stop within one key when a slice fills and carry one merged entry forward, instead of copying all versions of one hot key into memory at once.
- **Backpressure:** if all `max_workers` sets are busy, another store's `Loan` queues for the next free worker instead of allocating extra buffers.

### Pool 4: Shared Read and Scan Buffer Pool

- **`get`** writes into a caller-provided buffer (or lends in place, as `embed/` and `rust/` already do). Entries copied out of a memtable under the `ReadHandle` lock copy directly into that buffer—never holding an unpinned pointer into a memtable slab outside the lock.
- **`scan`** checks out one slot from `Env`'s scan pool (capped at `max_concurrent_scans`, ~700 KiB per slot for run blocks and memtable chunks) and returns it on `Scan.close`.
- **Oversized blocks** draw from `Env`'s bounded oversize buffer budget; if exhausted, the read fails loudly with `TooBusy`.

### Pool 5: Accounted Table Metadata Budget and Shared Table Records

Table indexes and Bloom filters grow with total data on disk (~20 MiB per GiB of entries, which take less on disk once compressed). Reserving them up front for a hypothetical 600 GiB store wastes RAM on small partitions, yet leaving them uncounted lets a host OOM by opening too many partitions—and deep-copying `TableSet` seven times per cycle adds a pause that grows with table count (*measured* on devbox, 40-byte keys):

| tables | store size (approx.) | allocations per copy | time per copy |
|---:|---:|---:|---:|
| 1,000 | 8 GiB | 2,002 | 0.03–0.1 ms |
| 12,800 | 100 GiB | 25,602 | 0.5–1.3 ms |
| 75,000 | 600 GiB | 150,002 | **7–11 ms** |

- **Share immutable table records and pack each index into one buffer:** each table has one record holding its `TableInfo`, single-buffer block index (replacing ~500 per-block key allocations), and Bloom filter. A `TableSet` stores 4-byte record IDs, turning a 75,000-table copy into one 300 KiB copy.
- **Explicit admission accounting:** every `Table` records its exact index + filter byte size against `Env`'s `metadata_bytes_max` ceiling when loaded or created, and releases it when the table drops.
- **Fail loudly on admission:** if `Store.open` or `Store.import` would push `Env` past `metadata_bytes_max`, it fails loudly with **`MemoryFull`** instead of opening the store and risking a silent OOM kill later.
- **Fail loudly on growth:** if a running store's flush or compaction would breach `metadata_bytes_max`, `xf` refuses the allocation and stops that store cleanly (`Stop::MemoryFull`) rather than letting Linux OOM-kill the entire multi-partition process.
- **Future escape hatch (Step 6):** for nodes holding hundreds of GiB per host, cold table indexes can move into the shared block cache at the cost of one extra disk read on a cache miss.

---

## 4. What Happens When Any Limit Is Reached

Every limit has one explicit, predictable outcome. **No local limit may ever change what a record writes or when a cycle ends.**

| limit reached | who sees it | what `xf` does | changes root hash? |
|---|---|---|---|
| Record exceeds `record_bytes_max` | Every replica alike | `RecordTooLarge`; caller applies empty batch at same LSN | No |
| Cycle reaches `memtable_bytes_max` or `cycle_records_max` | Every replica alike | Cycle ends deterministically | Deterministic |
| Block cache full | Nobody | Evicts S3-FIFO blocks | No |
| Scan pool or oversize read budget full | Caller of that `scan` / `get` | Fails loudly with `TooBusy` (retryable; `apply` unaffected) | No |
| Worker pool full | Store helper / `Loan` | Queues for next free worker; `apply` paces smoothly | No |
| Slab pool under pressure | Local readers, then writers | 1. Expires oldest snapshot-pinned memtables across stores (`SnapshotTooOld`).<br>2. Raises a **checkpoint advisory** on the largest quiet memtable so the host leader can emit a logged checkpoint record (ending that cycle identically on all replicas).<br>3. Backpressures `apply` while a flush is returning slabs; if no flush can free a slab, fails loudly with `MemoryFull` instead of OOMing. | **No** |
| Metadata budget full on `open` / `import` | Caller of `open` / `import` | Fails loudly with `MemoryFull` before admitting the store | No |
| Metadata budget full during flush / compaction | That store | Stops that store (`Stop::MemoryFull`); other stores in the node keep running | No |
| OS lacks memory at `Env` startup | Node boot | Fails immediately at boot before serving traffic | No |

### Dynamic runtime reconfiguration

Because `Env` owns all five pools—and none of them affect stored bytes—an operator can resize them at runtime without restarting the node:

- Raise or lower `cache_bytes_max` (the sharded cache shrinks by evicting).
- Add slabs to or drain free slabs from the `SlabPool`.
- Adjust `max_concurrent_scans`, `max_workers`, or `metadata_bytes_max` (lowering below current usage stops new admissions until usage drops).

---

## 5. Node Memory Budget Example (24 Stores on a 24 GiB Node)

*Calculated* for 24 stores on the Restate workload (~1.1 GiB on disk per store, 24 GiB cgroup limit including Linux page cache). In "today", the total is *measured* with 24 stores. The rows are one *measured* store times 24, and add up to 5.6 GiB, so 0.6 GiB is not explained: see [FINDINGS.md](../compare/FINDINGS.md#what-the-memory-is). The other columns are *estimates*. All figures in `MiB` / `GiB` (`1024`-based):

| component (24 stores combined) | today (`0.0.1`) | node `Env` (typical) | node `Env` (hard cap) |
|---|---:|---:|---:|
| Active + flushing memtables (slab pool) | ~1,330 MiB | ~700–1,050 MiB | **1,536 MiB** (384 × 4 MiB slabs) |
| Shared sharded block cache | ~1,900 MiB | 768 MiB | **768 MiB** |
| Shared worker buffers (8 workers) | *(in allocator)* | ~32 MiB | **128 MiB** (incl. oversize pool) |
| Shared scan pool (32 concurrent scans) | *(in allocator)* | ~22 MiB | **64 MiB** (incl. oversize pool) |
| Table indexes, filters, manifests (24 stores) | ~1,075 MiB | ~960 MiB | **1,280 MiB** (admission ceiling) |
| Allocator slack / fragmentation | ~1,400 MiB | ~150 MiB | ~200 MiB |
| **Total `xf` process RSS** | **~6.2 GiB** *(unbounded on tiny keys)* | **~2.6–2.9 GiB** | **<= 3.9 GiB** *(hard ceiling)* |
| **Remaining for Linux page cache (24 GiB node)** | ~17.8 GiB | **~21.1–21.4 GiB** | **>= 20.1 GiB** |

Why this matters operationally and for speed:
- **Hard OOM ceiling:** even under adversarial 4-byte keys, a scan storm, and 24 concurrent partitions, `xf` stays under **3.9 GiB** and fails loudly at the pool boundary instead of triggering an OS OOM kill.
- **Closes the 24-store memory gap, and should narrow the EBS gap:** cutting process RSS from **6.2 GiB** to **~2.7 GiB** is below RocksDB's 2.9 to 3.1 GiB and returns **~3.5 GiB** directly to Linux's page cache. On 24-store EBS, `xf` jumped from **91,000 rec/s** (24 GiB cgroup) to **133,000 rec/s** (64 GiB) with more memory. How much 3.5 GiB gains is not measured: the stores have 26 GiB of files, so about 80% of them would fit in the page cache, up from about 70%.

---

## 6. What Blood 0.0.23 Can and Cannot Do

Checked with Blood 0.0.23:

| Blood 0.0.23 behavior | Design consequence |
|---|---|
| No custom allocator parameter on `Vec` or `Map`. | Each slab is one `Vec<u8>` indexed by 4-byte offsets—zero `unsafe` code needed in `engine/`. |
| `provide { std.mem.Arena }` cannot outlive its block. | Does not fit memtables or pools that outlive a call. |
| `Vec.push` grows silently past initial capacity. | Wrap `Vec<u8>` in a small checked `FixedBuf` that asserts its own byte ceiling before every write. |
| `Map` allocates even at steady size (3 allocs in 100k replacements). `VecDeque` allocates 0. | The sharded cache uses fixed-size open-addressed tables per shard rather than `Map`. |
| No built-in partial page return in `std`. | Optional `madvise(MADV_DONTNEED)` lives behind a 5-line `extern service` in `disk/` (beside `SyncCall`), never in `engine/`. |
| `std.perf.heap_allocs()` counts per thread. | Allocation tests check both writer and helper threads. |
| `@budget(max_heap_allocs: 0)` traps at the exact allocating line. | Pinpoints regressions immediately in `allocation_tests.blood`. |
| `blood profile --alloc` lists every function that calls the allocator. | Lets `gate/` enforce a static allowlist across unreachable branches too. |

---

## 7. Verification: Proving Memory Stays Bounded

1. **Per-call allocation ratchet in simulation:** the simulator reads `heap_allocs()` around `apply`, `Loan.advance`, `get`, and `Scan.visit` on both writer and helper threads. Only explicitly named events (new table metadata, manifest/root change, rare oversize pool checkout) may allocate. Seeds must cover 4-byte keys, keys in rising order, max-size records, single-key merge storms, and more snapshots than the pool can hold.
2. **Hot-path `@budget(max_heap_allocs: 0)`** in [`engine/tests/allocation_tests.blood`](../engine/tests/allocation_tests.blood) (tightening `apply_one` from 8 allocations down to 0).
3. **Static allocator allowlist in `gate/`:** compare `blood profile --alloc` over `engine/` non-test functions against a checked-in allowlist so no new allocating function enters the hot path unnoticed.
4. **Exhaustion fault tests (loud failure):** dedicated tests drive every pool—slab pool, scan pool, worker pool, oversize pool, and `metadata_bytes_max`—to 100% and assert that `xf` returns `TooBusy`, `SnapshotTooOld`, or `MemoryFull` cleanly without exceeding its cap and without changing any root hash.
5. **Planted bug check:** a mutant that pushes past a `FixedBuf` limit or bypasses metadata admission must fail the test suite.

---

## 8. Implementation Steps

Each step delivers value on its own and changes **no stored bytes** through Step 4:

| step | work | changes roots? | what it gives |
|---:|---|:---:|---|
| 1 | **Allocation ratchet + `Env` skeleton.** Add simulated `heap_allocs()` tracking with current ceilings, add a 75,000-table benchmark to `measure`, and introduce `Env` owning local budgets. | no | Stops regressions; surfaces large-store pauses; gives multi-store pools a home. |
| 2 | **Arena B+ tree memtable + `SlabPool`.** Uniform 4 MiB slabs from `Env`, O(1) free on flush, prompt drop of flushed memtables from snapshots, and loud `MemoryFull` / checkpoint advisory at cap. | no | Fixes the 746 MiB blowup and 951 ms of freeing work, makes memtable writes 2× faster, caps node memtable RAM. |
| 3 | **Shared table records + shared sharded S3-FIFO block cache in `Env`.** 4-byte table record IDs, single-buffer indexes, metadata budget admission, and 64–128 cache shards keyed by `ContentId` prefix. | no | Eliminates 7–11 ms 75k-table copy pauses, cuts 24-store cache RAM, eliminates cross-core cache lock contention, and boosts 24-store EBS. |
| 4 | **Shared worker and scan pools.** Per-worker reusable buffers (`max_workers`), `max_concurrent_scans` with `TooBusy`, and bounded oversize pool. | no | Complete hard memory ceiling for the whole node; zero-alloc per-record hot path. |
| 5 | **Next format version:** count real 26-byte entry+index overhead in `Entry.bytes_len` (Option B), and cut table blocks *before* overfilling `block_bytes_target`. | **yes** | Keeps a cycle of tiny entries within 36 MiB and eliminates oversized-block cache misses. |
| 6 | **Optional: cacheable cold table indexes.** | maybe | Lets nodes hold hundreds of GiB of data without pinning all indexes in RAM. |

**Measure every step** on `trial cost`, `trial measure`, and `compare/` (1 store and 24 stores, NVMe and EBS). Any step that regresses `compare/` throughput by more than 2% or raises 24-store RSS requires an explicit decision before landing.

### Fast-follow queue right after tagging

Once the `0.0.1` tag is cut, execute these four zero-format-change code wins in order (ordered by payoff-to-effort):

1. **Single-buffer table indexes + shared immutable table records** (`engine/table.blood`, `engine/manifest.blood`, `engine/read_state.blood`): pack each table's ~500 per-block lowest-key allocations into one contiguous `Vec<u8>`, and store 4-byte record IDs in `TableSet`. Eliminates the 7–11 ms / 150,002-allocation copy pause at 75,000 tables with zero API churn.
2. **Release older frozen memtables from snapshots at `1/16`** (`engine/read_state.blood`): ~25–40 lines to advance `cycle_oldest` once the prior cycle's flush table becomes visible, so snapshots taken during `[0, 1/16)` never pin two memtables when one is already on disk. A scan that is already open still reads the older memtable by its cycle, and `ReadState.chunk` traps if it is gone, so open scans must keep it.
3. **`Env` + shared sharded S3-FIFO block cache** (`engine/cache.blood`, `engine/read_state.blood`): 64–128 shards keyed by `ContentId` prefix. Reclaims ~1+ GiB across 24 stores, removes cross-core cache lock contention, and lifts 24-store EBS throughput immediately.
4. **Arena B+ tree memtable + `SlabPool`** (`engine/memtable.blood`, `engine/read_state.blood`): integrate the single-block B+ tree prototype into uniform node slabs—eliminating the 746 MiB tiny-key blowup, cutting memtable write latency in half (`484 → 240 ns`), and dropping `retired`, incremental `shrink`, and backward-scan fences.

---

## 9. Open Decisions Before Step 1

1. **Slab size (`2 MiB` vs. `4 MiB`):** 4 MiB nearly fits every single write in one slab (the largest needs 263 bytes more), at the cost of 4 MiB minimum for a quiet store. If hosts run 500+ mostly idle partitions, 2 MiB slabs (with rare >2 MiB records taking an oversize slab) halve idle memory.
2. **Boot-time page faulting (`prefault: bool`):** should `Env` touch all reserved slab/cache pages at boot (catching OS memory exhaustion before serving traffic, at the cost of holding full RSS even when quiet), or leave demand-paging as the default with `prefault: true` opt-in for strict appliances?
3. **Checkpoint advisory API:** when `SlabPool` crosses a high-water mark (say 80%), should `Env` expose a simple `needs_checkpoint() -> Option<StoreId>` query so the host leader can log a checkpoint record on the largest quiet memtable proactively before `apply` hits backpressure?
4. **Metadata exhaustion on a running store:** refusing `open`/`import` with `MemoryFull` is clearly right; when an *already-open* store grows past `metadata_bytes_max` during compaction, should it stop with `Stop::MemoryFull` (keeping the other 23 stores alive and letting the operator rebalance/resize `Env`) or pause compaction until another store closes/resizes?
