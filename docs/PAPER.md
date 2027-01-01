# `xf`: A Deterministic Embedded Key-Value Store

*`v0.0.7` · Experimental · Apache 2.0*

**Abstract.** Distributed databases built on Raft, Paxos, or Viewstamped Replication already maintain a durable, ordered log, yet conventional embedded LSM-trees below them add a second write-ahead log, divergent background compaction, and unpredictable write stalls. `xf` is an embedded, ordered key-value store written in Blood (with C and Rust bindings) that drives flush and compaction boundaries strictly from the caller's log. Replicas with the same configuration and operators build byte-identical SSTables and BLAKE3 root hashes regardless of thread schedules, local readers, cache sizes, memory budgets, or crash points. A machine-checked Lean 4 proof bounds compaction backlog for every valid configuration and key distribution. On an AWS Graviton5 local NVMe host (`m9gd.2xlarge`, memory-capped cgroups), `xf` replays a single Restate-modeled partition 49% faster than RocksDB 11.14 (44,860 vs. 30,093 rec/s) with 47% less CPU after fill, 5.6× fewer disk reads, and zero post-run settling (vs. 10.5 s). Across 24 concurrent partitions at 24,000 rec/s total (13 GiB cgroup, files exceeding page cache), `xf` with a shared `Env` beats split RocksDB on p99.9 and max wait (1.87 / 16.8 vs. 2.03 / 25.4 ms) with 22% less CPU after fill and 422 MiB less peak RSS, while deterministic first-cycle staggering keeps NVMe writes flat at ~135 MB/s and arrival-to-commit wait at 0.39–0.48 ms p99 / 1.02–1.93 ms p99.9 even when all partitions start empty together. The principal trade-offs are synchronous compaction on early checkpoint records, slower forced-checkpoint bulk inserts, and reliance on a pre-alpha compiler.

---

## 1. Design Objectives and Thesis

**`xf` is a deterministic, embedded, ordered key-value store for distributed databases and replicated systems.** Replicas must converge. The design puts byte-identical replicas, crash safety, and predictable compaction work ahead of peak burst throughput and local convenience.

Embedded log-structured merge-tree (LSM) stores such as RocksDB, Pebble, and Badger buffer writes in memory, flush sorted immutable table files (SSTables), and merge tables across levels in background threads. They usually provide durability through a write-ahead log (WAL), and their flush thresholds and compaction schedules can differ between nodes.

A replicated state machine already has a durable, ordered log whose entries carry strictly increasing log sequence numbers (LSNs). Running a conventional LSM-tree underneath it adds three costs:

1. **Divergent physical layouts.** Background compaction produces different table files and stalls at different times on replicas holding the same logical state. Comparing replicas or shipping incremental state then requires extra machinery above the store.
2. **Compaction debt and back-pressure tuning.** Conventional LSM-trees absorb write bursts by letting background compaction lag behind up to configured limits on level-0 (L0) files and pending compaction bytes. Tuning slowdown triggers and rate limiters for a given disk and workload is fragile; when a burst lasts longer than expected, writes stall while compaction catches up.
3. **Duplicate durability.** The caller logs and replicates every write, yet the store maintains its own WAL, recovery path, and local file numbering.

**`xf` makes table layout and cycle boundaries deterministic.** It takes ordered log records with strictly increasing LSNs and writes immutable tables whose filenames derive from their contents. The implementation uses [Blood](https://github.com/anomalyco/blood), with a C interface (`embed/`) and a Rust binding (`rust/`).

The store has five properties:

- **Byte-identical replicas.** Two stores with the same configuration and operator implementations that apply the same records build identical tables and root hashes. This holds regardless of thread scheduling, batching, local readers, cache size, memory budgets, helper threads, or crash points.
- **Compaction paced by the log.** Compaction runs in fixed slices on a schedule set by the log, paying each cycle's work on time instead of accumulating debt. If a helper thread or disk falls behind, `Store.is_waiting` signals the caller to pace incoming records. A machine-checked Lean 4 proof bounds compaction backlog in bytes for every valid configuration and key distribution (a slow disk can still delay writes).
- **Content-addressed roots.** A root is the store state described by a manifest naming its tables, LSN, configuration, and format and operator versions. The root hash is the BLAKE3 hash of that manifest. Every table's filename is the BLAKE3 hash of its tail (index, Bloom filter, footer), and the index stores a hash of every block. These hashes support end-to-end corruption detection, O(1) replica comparison, and incremental exports.
- **One log.** `xf` keeps no separate WAL. The caller's log is the only log: `apply` can return before a record reaches disk, `lsn_durable` reports what survives a crash, and the caller replays every record after `lsn_durable` on restart.
- **One set of memory budgets for many stores.** Stores on one node can share an `Env` that budgets their memtables, snapshots, block cache, table metadata, and large compaction steps together (Section 5). These budgets bound accounted engine memory, not total process resident set size (RSS).

### Where `xf` fits—and where it doesn't

`xf` expects one ordered log per store:

- **Good fit:** Replicated state machines with one ordered log per store that replay committed records after a crash—Raft, Paxos, or Viewstamped Replication state machines, partitioned tablet or region stores, and replicated coordination metadata.
- **Needs a buffer above the engine:** Systems that apply uncommitted state speculatively and may need to undo recent writes. `xf` applies only committed records and has no internal undo path.
- **Poor fit:** Systems where thousands of independent consensus groups share one local storage engine, page servers that read state at arbitrary past LSNs, and non-replicated local caches that want unlogged writes or local flushes.

### What `xf` explicitly gives up

The caller accepts six constraints:

- **No local, unlogged writes.** Every write that must stay consistent with replicated state goes through the log, including index backfills and online migrations.
- **No local `flush()` or `checkpoint()`.** Ending a cycle on one node would give it a different root from its replicas. Checkpoints are log records.
- **Deterministic, non-expanding merge operators.** Operators must be associative, and a merge result must contain no more bytes than its inputs together.
- **Fixed-version protocol.** Changes to stored bytes—configuration limits, operator versions, or on-disk format—take effect at an agreed LSN in the log, not at process restart.
- **No burst debt.** Paying compaction on schedule limits burst absorption, and early checkpoint records finish remaining cycle compaction synchronously (Section 8).

---

## 2. Determinism by Construction

Local state easily perturbs stored bytes: a hash map iterates in random order, a cache miss shifts compaction timing, or a reader pins an SSTable and changes a merge decision.

`xf` separates the state machine from filesystem operations:

| Package | Role | Allowed effects |
|---|---|---|
| `engine/` (`xf`) | State machine: memtables, pacing, compaction planning, merging, snapshots, block cache, table format | `caps: []`; file access goes through `TableFiles`. Tests may use more (`test_caps`). |
| `disk/` (`xf.disk`) | Durability: directory locking, write/sync ordering, `fsync` failure handling, recovery, open-file cache, exports | `caps: [.Fs]` plus foreign-function calls for `fsync` (`disk/sync_once.blood`) and read-ahead hints (`disk/read_ahead.blood`). |

Blood enforces service requirements at compile time. Production code in `engine/` has no clock, filesystem, or scheduler capability and asks only for `TableFiles` and `Operators`. Whole-store tests provide only those two services, so calling a clock or filesystem from the engine fails to compile.

Inside `engine/`, three rules keep local state from changing stored bytes:

1. **Budgets count logical entry bytes, never compressed file bytes.** Table, level, and compaction budgets count each entry as 9 bytes of framing plus key and value length, while cycle progress counts 26 bytes per entry to approximate in-memory B+ tree overhead. Changes to compression or local caching cannot shift cycle boundaries.
2. **Snapshots retain old tables instead of embedding old versions in SSTables.** Keeping old versions inside SSTables (as RocksDB does) lets local reader timing alter compaction output. In `xf`, snapshots hold references in `ReadState` (`engine/read_state.blood`). Per-store `LocalOptions` caps and shared `Env` budgets (Section 5) bound that retention, expiring old snapshots with `SnapshotTooOld` rather than changing table contents.
3. **Deterministic encoding.** `TableBuilder`, `BlockBuilder`, and the in-engine LZ4 compressor (`engine/compress.blood`) depend on no external compression library. Encoding is deterministic, and the decoder strictly validates block structure, trailing nibbles, and output length.

### Language mechanisms in Blood

Blood provides five mechanisms that directly back the engine's invariants (see [ARCHITECTURE.md](ARCHITECTURE.md) for package structure and permit types):

- **Compile-time effect isolation.** Marking `engine/` with `caps: []` prevents direct calls to clocks, randomness, or OS filesystems at compile time.
- **Swappable effect handlers.** Production code overrides `Fs.sync` in ten lines (`disk/sync_once.blood`) to call Linux `fsync` without retrying `EINTR`, and in-memory read paths return `WouldBlock` without requesting filesystem access. Crash and fault tests run unmodified `xf.disk.Store` over deterministic disk simulators.
- **Linear handles and write permits.** `Store`, `Reader`, `Snapshot`, `Scan`, `Loan`, `Export`, `Directory`, and `DiskPermit` are `linear`: forgetting to close a handle or return a lent compaction job fails to compile. Once a store becomes multi-threaded, only one thread can hold a write permit under `DiskLock`, and any fatal I/O error permanently blocks further file mutations.
- **Bounds-checked types and release-active assertions.** Refinement types bound cycle progress, assertions stay active in release builds, and plain integer arithmetic traps on overflow.
- **Deterministic `@budget` traps and in-language verification (`pkg/verify`).** Hot-path tests trap on unexpected heap allocations, buffer copies, or step-count regressions without relying on wall-clock timings, while bounded model checking (`explore`), code-to-model refinement (`refine`), and linearizability checks run alongside production code.

---

## 3. Cycle-Scheduled Compaction and the Backlog Proof

### One cycle

Writes collect in an active memtable until one of three log-driven rules ends the cycle:

- the cycle's entries reach `memtable_bytes_max` (32 MiB in `Config.default()`, counted as `26 + key.len + body.len` per entry),
- the cycle reaches `cycle_records_max` records (65,536), or
- a record sets `is_checkpoint = true`.

When a cycle ends, its memtable freezes and the next cycle begins immediately. At most one unpublished root may wait; if a record would end the next cycle before the previous root is durable, the store publishes that root first.

```mermaid
flowchart LR
    R["Cycle n: records"] --> AM["Active memtable n"]
    AM -->|"cycle ends"| FM["Frozen memtable n"]
    FM -->|"Cycle n+1, 0 to 1/16"| FL["Flush table n (defines root n)"]
    FL -->|"First half, 1/16 to 1/2"| H1["flush n → L1, L2 → L3, L4 → L5"]
    H1 -->|"Second half, 1/2 to 1"| H2["L1 → L2, L3 → L4"]
```

Odd and even halves keep each level from acting as both source and target in the same half. All jobs in a half are independent and depend only on the prior root.

### Pacing, helper threads, and cycle staggering

Records advance cycle progress from `0` to `65,536`. Without a helper thread, each applied record runs a slice of the cycle's flushing or compaction proportional to log progress, working up to twice as far ahead as required (`LEAD = 2`, capped per record) so an unexpected checkpoint has less work left to finish. A checkpoint record finishes the cycle's remaining compaction synchronously, so callers must weigh checkpoint frequency against checkpoint latency.

To keep disk I/O off the apply thread, a caller can offload the current flush slice or odd/even compaction half to a background helper thread (`Store::start_helper` in Rust; `Store.lend` / `Loan.advance` / `Store.take_back` in Blood). The helper builds tables in the background, while the store installs those tables only at fixed log-progress points (`1/16` for the flush, `1/2` for the first compaction half, and cycle end for the second). Because visibility depends only on the log, helper timing **never changes a root hash**. If the helper falls behind, `Store.is_waiting` tells the caller to slow incoming writes early instead of stalling at the cycle boundary.

**Deterministic first-cycle staggering.** When many partitions share one disk and receive records at similar rates, aligned cycles end in the same second and saturate the disk with simultaneous flushes. Creating each partition with `Config::default().staggered(partition, total_partitions)` assigns a deterministic 16-bit `first_cycle_from` offset (`0..=65,535`) recorded in the manifest, spreading first-cycle endings across a full cycle while leaving every later cycle full-sized. Every replica of a partition must pass the same `(partition, total_partitions)` so their manifests and roots match. Unequal partition rates or simultaneous checkpoint records across partitions can bring stores back into step ([DESIGN.md](DESIGN.md#stores-that-take-turns)).

### Proving the backlog stays bounded

**The proof bounds logical compaction work in bytes, not elapsed wall-clock time.** A fixed work budget avoids rate-limiter tuning only if each cycle can remove as much work as arrives.

`engine/plan.blood` selects tables to move down when a level exceeds its limit or its dynamic share of deeper levels (each level's target shrinks when deeper levels shrink, so tombstones drain down):

1. Group adjacent tables until each group (except possibly the last) holds at least half the target table size.
2. Repeatedly pick the group with the lowest overlap-to-size ratio in the level below (breaking ties by lowest key) until the level meets its goal or the next group would exceed the level's per-cycle work budget.
3. If the store outgrows its planned capacity (293 GiB in `Config.default()`), the planner raises the effective growth factor to fit the deepest level and scales intermediate limits and budgets proportionally.

**Why grouping matters.** Scoring individual tables fails: many tiny tables in level $k$ can all overlap one full-sized table in level $k+1$, charging each tiny table for the entire large table below and exhausting the level's work budget while removing almost nothing. Writing the Lean 4 proof exposed this counterexample directly. Grouping small neighbors to at least half the target table size bounds shared-boundary overhead across the level to at most `2 * level_bytes` (`proof/budget.lean`).

`proof/budget.lean` (checked with zero `sorry`s) proves for every valid configuration and any key distribution:

- While a store does not shrink, levels $1 \dots n$ end every cycle within the sum of their limits plus one flush per two levels.
- When a store shrinks after its growth factor has increased, levels stay within a bound derived from the peak growth factor and drain back to their targets.
- For non-checkpoint records, compaction reads stay within the work due for that record (or its allowed work-ahead) plus two entries, asserted at runtime in `apply`.

Because Lean checks a mathematical model rather than compiled code, `proof/run.sh` cross-checks the model's limits, goals, due work, and chosen table groups against `engine/plan.blood` and `engine/config.blood` on 12,000 random cases with zero differences.

---

## 4. Storage Format, Reads, Filters, and Exports

Each store writes versioned manifests (magic `XFM8`) and immutable sorted tables (magic `XFT5`). Format mismatches fail loudly at open with `StoreRefused.Corrupt` rather than reading incompatible bytes; all replicas of a partition must agree on configuration, operators, and format version.

A table (`engine/table.blood`) is one immutable file:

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

- **Tail-hashed naming.** The filename is the BLAKE3 hash of the tail (index + filter + footer). Because the index stores the 32-byte BLAKE3 hash of every compressed block, the filename commits to every byte of the file. A point read verifies one block without reading the rest, and catches valid blocks read from the wrong offset or a stale table.
- **Prefix-compressed blocks with LZ4.** A block ends before the entry that would exceed 16 KiB in memory (unless one entry alone is larger). Keys share prefixes with restart points every 16 entries (`RESTART_INTERVAL = 16`). The in-engine LZ4 encoder (`engine/compress.blood`) compresses blocks when doing so saves at least 1/8th, and `BlockBuilder` decompresses every written block to assert byte equality (`check_packed`) before discarding the original bytes.
- **Reads and the S3-FIFO block cache.** Table indexes and Parquet-style split-block Bloom filters (12.8 bits/key, ~0.4% false-positive rate) stay in memory. A point lookup reads at most one block per level and usually none from a table lacking the key. Scans issue two-block-per-level read-ahead (`Scan.expect` overlaps read-ahead across scans), and sequential compaction reads buffer whole blocks in 256 KiB chunks (`engine/run_reader.blood`). The S3-FIFO block cache (`engine/cache.blood`) keys blocks by BLAKE3 hash and admits them only after hash verification, reducing scan pollution without ever serving unchecked or stale bytes.
- **Lock-light reads without a snapshot.** `Reader.get` copies in-memory versions under a read-mostly lock and probes cached blocks by hash without taking a snapshot slot, falling back to a snapshot only on a cache miss or when a hot key accumulates thousands of unmerged operands in memory. `Reader.get_in_memory` returns `WouldBlock` on a cache miss. Open tables are reference-counted (`Shared<Table>`), and scans release their shares between calls.
- **Bottom-only compaction filters.** Compaction drops values rejected by `Operators.keep` only at the bottom level so older values deeper down cannot resurface; reads apply `keep` too so compaction timing never changes read answers.
- **Incremental verified exports.** `Store.export` places a non-expiring hold on the published root (at most one active hold per store) and copies only the tables the destination lacks, followed by the manifest. `Store.import` verifies every byte against the trusted root hash; the caller then replays the remaining log.
- **Golden format checks.** `disk/golden/` pins reference stores and exports for the current format (and older rejected formats) so any accidental byte change fails `golden_tests.blood` on x86-64 and ARM64.

### Key design choices and alternatives considered

| Choice in `xf` | Alternative rejected | Why |
|---|---|---|
| Write a flush table before merging into L1 | Merge the frozen memtable straight from RAM into L1 (as TigerBeetle does) | Costs 1× extra write amplification, but publishes a durable, log-trimmable root right after each cycle without waiting for L1 compaction |
| End cycles by bytes, record count, or checkpoint record | Fixed number of records per cycle | Callers write variable-sized records; a fixed count alone does not bound memory |
| Snapshots pin existing tables (`LocalOptions` bounds) | Keep old versions inside SSTables (as RocksDB does) | Local reader timing would change compaction output and break replica convergence |
| Content-named tables (`<blake3>.table`) | Sequential file numbers | Content hashes support end-to-end verification, O(1) replica comparison, and incremental exports |
| Apply `keep` filter only at the bottom level | Filter at every level | Dropping a value in an upper level could expose an older version underneath |
| Under memory pressure, shrink cache, expire snapshots, or apply retryable back-pressure (`MemoryFull`) | End a cycle early when all stores together hold too much | Neighboring stores differ between replicas, so equal logs would diverge |
| Whole-store manifest file | Append-only manifest changelog | One small file to hash, publish atomically, copy on export, and compare across replicas |

---

## 5. Bounded Memory for Many Stores

A node hosting one store per partition may run many stores in the same process. An `Env` gives those stores one shared set of budgets, and partitions can be added or removed dynamically at runtime (`Store.create_in`, `Store.open_in`, `Store.import_in`, `Store.close`) up to `min(memtable_bytes_max / 1 MiB, 4,096)` concurrent stores per `Env`. Cache and metadata budgets also resize live (`Env.resize_cache`, `Env.resize_metadata`), while `memtable_bytes_max` is sized once when the `Env` is created. A host may separate workloads across multiple `Env`s; a store opened without one gets a private `Env`, and every store keeps its own snapshot retention limits (`LocalOptions`).

**What `Env` bounds—and what still allocates dynamically.** `Env.new` allocates its internal seat tables, slab free lists, and (with `prefault: true`) all 1 MiB memtable and snapshot slabs at startup. Cached blocks, opened table tails, per-store compaction work buffers (~5 MiB typical after first flush), and per-call read/scan/compaction transients still allocate dynamically after startup. Each is bounded: cached blocks and table tails stay under `cache_bytes_max` and `metadata_bytes_max`, work buffers are reused and trimmed back to 1 MiB after oversize steps, and read/merge outputs are bounded by `record_bytes_max` and the non-expanding operator laws. `Env` bounds accounted engine memory, not total process RSS ([STATIC_MEMORY.md](STATIC_MEMORY.md#8-uncounted-items-and-known-limits)).

| Budget in `EnvConfig` | What it covers | When it runs out |
|---|---|---|
| `memtable_bytes_max` | Active and flushing memtables in fixed 1 MiB slabs. Each store reserves its ceiling at open (67 MiB with `Config.default()`, or 1.57 GiB for 24 stores). | `open` fails with `MemoryFull`. An open store holds its reservation so `apply` never waits for slabs. With `shared_memtables`, stores reserve nothing at open and `apply` can return retryable `MemoryFull` back-pressure. |
| `snapshot_slab_bytes_max` | Frozen memtables retained only for snapshots | Oldest snapshots across stores expire with `SnapshotTooOld`. |
| `cache_bytes_max` | One S3-FIFO block cache for all stores (up to 64 shards), keyed by BLAKE3 block hash | Evicts blocks; lookups release the shard lock before parsing or searching. |
| `scans_max`, `snapshots_max` | Reader scans and snapshots (each writer keeps one reserved slot of each) | Readers receive retryable `TooBusy`. |
| `oversize_bytes_max` | Flush and compaction buffers over 1 MiB | Steps wait in FIFO arrival order outside store locks so they cannot deadlock. |
| `metadata_bytes_max` | Table indexes, Bloom filters, footers, boundary keys, and table lists | Relief ladder below, then retryable `MemoryFull` back-pressure from `apply`. |

**Shared memtable pool (`shared_memtables`).** Memtable reservations scale with `record_bytes_max`; a store configured for very large records reserves hundreds of MiB even when mostly idle. With `shared_memtables` (off by default, changing no stored byte), stores reserve nothing at open—allowing one `Env` to host dynamically growing partition counts up to its seat cap—and acquire every slab a record could need before writing, or none. If the pool lacks slabs, `apply` returns retryable `MemoryFull` back-pressure with no LSN or root change. Callers retry the same record once memory clears rather than skipping it; `Store.memtable_bytes` and `Store.trim_free_slabs` let the host reclaim idle slabs from quiet stores ([STATIC_MEMORY.md](STATIC_MEMORY.md#23-memtables-that-stores-share)).

**Frozen memtables release promptly.** A frozen memtable finishes flushing by `1/16` of the next cycle (or earlier on a checkpoint), moving newer snapshots onto the flushed table. Returned slabs beyond what open stores' memtables can need are released back to the OS unless `prefault` is set, and slabs handed from one store to another are zeroed.

### Table metadata relief and fault isolation

Because index and filter memory grows with data size, `Env` tracks each store's metadata and relieves pressure in four steps:

1. **Stop admitting stores** once open stores reach 80% of `metadata_bytes_max`.
2. **Borrow from the cache:** metadata above its budget shrinks the shared S3-FIFO block cache by the deficit, returning space when metadata drops.
3. **Expire snapshots:** the writing store expires its oldest snapshots pinning replaced tables (`SnapshotTooOld`).
4. **Apply retryable back-pressure:** `apply` returns retryable `MemoryFull` without modifying LSN or root. Reads continue while writes wait until owning stores run cleanup (`apply` or `publish`), close, or are reclaimed, or the host raises budgets (`Env.resize_metadata`, `Env.resize_cache`).

**Containment after a trap.** If one store traps, the trapping thread calls `Env.release_oversize` immediately so neighbors stop waiting on the oversize gate. Once every call on the trapped store finishes, the host calls `Env.reclaim` to release its budget to healthy stores (see [STATIC_MEMORY.md](STATIC_MEMORY.md#6-fault-containment-zeroing-and-memory-hygiene) for handle-lifetime details).

---

## 6. Crash Consistency, `fsync` Failures, and Verification

### The storage contract (`docs/FAULTS.md`)

On Linux (ext4 and XFS), the kernel can mark dirty pages clean after a failed `fsync` (Rebello et al., USENIX ATC 2020). A second `fsync` can return `0` without persisting lost data, and after a process restart an unsynced manifest can remain visible in the page cache.

Five core rules in [FAULTS.md](FAULTS.md) address these failures:

1. **Strict publish order (Rule 1):** Write table pieces to `new` → `fsync(new)` → `rename` to `<hash>.table` → `fsync(dir)` → write `manifest.new` → `fsync(manifest.new)` → `rename` to `manifest` → `fsync(dir)` → only then advance `lsn_durable` and queue replaced tables for deletion.
2. **Never retry a failed or interrupted `fsync` (Rule 2):** Every file mutation requires a linear `DiskPermit`. Any fatal write, rename, or sync error (including `EINTR`, handled by a direct Linux `fsync` call without retry) sets `state.failure` and stops further writes by both writer and helper.
3. **Never trust a visible manifest or leftover table on open (Rules 3 & 4):** `Store.open` validates the manifest against `LogRange` (`trimmed..=highest`), checks every table's tail, and rewrites and re-syncs the manifest before deleting leftovers. Writes never reuse an existing table file.
4. **Non-blocking deletion:** The store deletes replaced tables incrementally on later records (or drains the queue during an idle `publish`), using a non-blocking lock attempt so cleanup never stalls concurrent I/O.
5. **Full-disk recovery (Rule 10):** A pre-allocated `reserve` file sized to the manifest lets `open` delete `reserve`, republish the manifest into that space, delete leftovers, and recreate `reserve`—provided no external process claims the freed blocks first ([FAULTS.md](FAULTS.md#known-gaps)).

### Verification methods

Six complementary methods target distinct failure classes:

| Method | Mechanism | What it covers and its limits |
|---|---|---|
| 1. Static checks & language rules | Blood effect isolation (`caps: []`), `linear` types & `DiskPermit` scoping, acyclic module layers, release-active assertions | Prevents unrequested OS/clock effects, leaked handles, unauthorized disk writes, and cyclic dependencies; checks only rules encoded in the compiler and [gate](../gate/README.md). |
| 2. Deductive proof | Lean 4 (`proof/budget.lean`) + 12,000-case conformance against `engine/plan.blood` and `engine/config.blood` | Proves compaction backlog stability and per-record logical work bounds for all valid configs; proves properties of the model, not compiled code. |
| 3. Bounded models | `pkg/verify` state-space exploration (`publish_order`, `export_order`, `log_contract`, `root_lifecycle`, `adoption`) + code replay | Exhaustively explores every reachable state of five protocol models (publish order, export order, log-range checks, root lifecycle, and adoption — up to ~11,000 states per model) and checks that the production implementation agrees across the explored transitions. |
| 4. Deterministic simulation | Single-threaded turn scheduler (`Turns.Lock`, `Turns.Disk`, `Nemesis`) with swarm workload mixes, `fsync` amnesia, `EMFILE`, `EROFS`, `EINTR`, short I/O, corrupt files, and hung syncs + exhaustive interleaving tests | Exercises 60,000+ multi-thread fault/crash/export seeds and linearizable reads deterministically; fidelity is bounded by the simulated OS model. |
| 5. Mutation, fuzzing & FFI sanitizers | Automated mutation testing across production files (`gate/mutate.sh`), 39 planted fault patches, coverage fuzzers, hot-path `@budget` traps, and 40,000 C-ABI seeds under ASan/UBSan | Surfaces test gaps, untrusted-input bugs, allocation regressions, and memory safety bugs across the FFI boundary; mutation and fuzz campaigns are run manually rather than on every commit. |
| 6. Real Linux filesystems & soaks | LazyFS power-cut runs, `dm-log-writes` flush/torn-sector replay, `dm-flakey` failed syncs (270 failures observed across ext4, XFS, and Btrfs), OS fault tests (`EROFS`, `EMFILE`), and two-replica release soaks | Validates kernel page-cache, journal, and `EIO` behavior; real-filesystem campaigns are run manually, not on every commit. |

**Testing the tests.** We validate the fault suites by planting bugs. In `trial/planted/`, `faulty_disk_tests` catches 24 of 24 storage-rule mutants and the Rule 2 simulator catches all 3 unlocked-step mutants within 215 seeds. Notably, `dm-log-writes` caught only **4 of 5** missing-sync mutants across ext4, XFS, and Btrfs—confirming that real-filesystem replay alone misses bugs that deterministic simulation catches.

### Related work

`xf` builds directly on prior systems: **TigerBeetle** for deterministic LSM compaction and safety discipline (while choosing full cycle flushes and general-purpose ordered KV storage over TigerBeetle's fixed-schema financial ledger), **FoundationDB** for single-thread deterministic simulation, **Rebello et al. (USENIX ATC 2020)** for Linux `fsync`-failure semantics, **S3-FIFO** for scan-resistant caching, and **Parquet** split-block Bloom filters. Conventional LSMs such as **RocksDB** and **Pebble** optimize for local flexibility, burst absorption via L0 debt, and single-node throughput; `xf` trades those away for byte-identical replicas and bounded logical compaction work. See [CREDITS.md](../CREDITS.md).

---

## 7. Embedding Beyond Blood

`embed/` exposes a C ABI over boxed Blood handles (`std.hot`). Operators use in-place buffers and reads lend bytes without copying (`xf_host_lend`). The boundary catches Blood traps (`XF_TRAPPED`) and host operator panics without unwinding across C; a trapped handle stays unusable and allocated until process exit, while a shared `Env` can reclaim its budget (Section 5).

The Rust crate (`rust/`) wraps the C ABI in borrow-checked `Store`, `Reader`, `Snapshot`, and `Scan` types with an optional background helper thread (`start_helper`). Cloned `Reader`s share a lock-free 64-slot handle pool for concurrent point reads without mutex contention, falling back to the base lock for `snapshot()` or when all 64 slots are busy. See [TUTORIAL.md](TUTORIAL.md), [INTEGRATING.md](INTEGRATING.md), and [C_API.md](C_API.md) for the full API, wire formats, and measured FFI call overhead (`+8` to `+25` ns).

---

## 8. Evaluation

### 8.1 Workload and methods

All benchmarks below ran on January 1, 2027 on an **AWS `m9gd.2xlarge`** (Graviton5 / ARM Neoverse-V3, 8 vCPUs with 7 usable under cgroup `CPUQuota=700%`, 32 GiB RAM / 28 GiB usable, 474 GB local NVMe SSD, ext4), compiled with Blood `0.0.30` and Clang `18.1.3`.

- **Partition replay (`compare/`):** Generates requests from a recorded [Restate](https://restate.dev) partition pattern (no adoption or endorsement implied): ~912-byte records mixing point gets, prefix scans, merge operators, and read-your-own-writes. The harness isolates the storage engine: it does not measure an application server, consensus round trips, or external log I/O. RocksDB `11.14.0` runs with its WAL disabled and LZ4 upper / Zstd bottom compression; `xf` runs with a helper thread (`helper=1`). Both run inside identical memory cgroups (which include Linux page cache), though internal cache and memtable layouts differ. Transaction completion measures apply/commit latency, not durable disk publication. Steady-phase throughput excludes separately timed post-run settling; settled write amplification includes settling. Every pair verified identical read answers and final store contents.
- **Measured revisions:** Measured on pre-release `v0.0.7` builds (`dc4a3a9` for partition replay, `aed53f6` for `kv-bench`; see [`bench-results`](https://github.com/pcholakov/xf/tree/bench-results) for exact revisions and build metadata).

### 8.2 Partition replay vs. RocksDB 11.14.0

Each row below is a single run per engine:

| Replay workload | Engine | Throughput (rec/s) | CPU after fill (s) | Settled WA | Latency p99 / p99.9 / max (ms) |
|---|---|---:|---:|---:|---|
| 1 store, unpaced (2M rec) | **`xf`** | **44,860** | **64.5** | **3.72×** | **0.39** / 0.87 / 3.10 *(tx)* |
| | RocksDB 11.14 | 30,093 | 122.6 | 5.45× | 0.44 / **0.69 / 2.42** *(tx)* |
| 1 store, paced 4k/s (400k rec) | **`xf`** | 4,000 | **15.0** | 3.75× | **0.28 / 0.46** / 3.26 *(wait)* |
| | RocksDB 11.14 | 4,000 | 21.3 | **3.27×** | 0.39 / 0.51 / **1.49** *(wait)* |
| 24 stores, paced 24k/s total | **`xf`** | 24,000 | **226** | **3.41×** | 0.48 / **1.87 / 16.8** *(wait)* |
| | RocksDB split | 23,999 | 290 | 4.33× | **0.41** / 2.03 / 25.4 *(wait)* |

*Unpaced rows report transaction latency; paced rows report open-loop arrival-to-commit wait.*

- **1 store (1 GiB cgroup, 200k retained requests, `batch=2` unpaced / `batch=32` paced):** Unpaced, `xf` processes **49% more records/s** using **47% less CPU after fill**, **5.6× fewer disk reads** (1,510 vs. 8,430 MiB), lower peak RSS (185 vs. 235 MiB), and **0.0 vs. 10.5 s** post-run settling—at the cost of larger on-disk files (1,081 vs. 787 MiB), slightly slower fill (55.5 vs. 53.3 s), and higher maximum latency (3.10 vs. 2.42 ms unpaced; 3.26 vs. 1.49 ms paced).
- **24 stores (13 GiB cgroup, 100k retained requests per store, `batch=32`, harness `stagger=140000`):** Against split RocksDB (one database per partition), `xf` with a shared `Env` uses lower peak RSS (2,640 vs. 3,062 MiB), 22% less CPU after fill, lower settled WA, lower p99.9/max wait, and 0.0 vs. 19.4 s settling, while reading more after fill (4,020 vs. 3,256 MiB), holding larger files (13,760 vs. 10,072 MiB), and filling slower (222 vs. 198 s).

### 8.3 Deterministic cycle staggering (24 aligned partitions)

The 24-store comparison above used the harness's fill stagger (`stagger=140000`). To isolate `Config::staggered`, we disabled harness stagger (`stagger=0`) so all 24 partitions started empty together at 24,000 rec/s total, and compared aligned `xf` (`A1`, `A2`) against `Config::default().staggered(i, 24)` (`B1`, `B2`, enabled via a local `compare/` patch `XF_STAGGER_OF=24`) in A–B–B–A order (two runs per configuration):

| Metric (24 stores, `stagger=0`, 200 s steady window) | Aligned (`A1` / `A2`) | `Config::staggered` (`B1` / `B2`) |
|---|---:|---:|
| Arrival-to-commit p99 (ms) | 4.72 / 2.36 | **0.48 / 0.39** |
| Arrival-to-commit p99.9 (ms) | 27.8 / 23.1 | **1.93 / 1.02** |
| Maximum wait (ms) | 133 / 111 | **22.1 / 22.8** |
| Busiest disk-write second after fill (MB/s) | 1,228 / 1,412 | **131 / 136** |
| Write amplification over the 200 s window | **3.02× / 3.02×** | 3.36× / 3.36× |

Offsetting each partition's first cycle cut paired p99.9 wait **14–23×** (paired p99 **6–10×**) and flattened peak NVMe write bursts **~10×** (from periodic 1.2–1.4 GB/s spikes every ~29 s to a steady ~135 MB/s stream; see the recorded 200-second timeline on [`site/bench.html`](../site/bench.html)). Fill time (~215–225 s) and peak RSS (~2,540 MiB) stayed similar across the two runs.

**Qualifications:**
- The 200-second window captured 163 cycle ends when staggered versus 144 when aligned, a plausible explanation for the higher windowed write amplification (3.36× vs. 3.02×).
- This experiment deliberately models synchronized, equal-rate partitions; unequal partition rates or simultaneous checkpoints across partitions can bring stores back into step.
- Logical contents matched across A and B, but root hashes differ between configurations because `first_cycle_from` is part of the manifest.

### 8.4 Four-engine microbenchmarks: where other engines win

To test `xf` outside partition replay, we ran `kv-bench --scale full` (`aed53f6`) on the same `m9gd.2xlarge` NVMe against **RocksDB 11.8.1** (via Rust crate `rocksdb` `0.25.0`), **fjall 3.1.13**, and **LMDB** (`heed` `0.23.1`). Eight representative phases from the 14-phase suite (all 14 phase digests matched across all four engines; full table in [`site/bench.html`](../site/bench.html)):

| Phase | `xf` (ops/s · p99) | RocksDB 11.8.1 | fjall 3.1.13 | LMDB (`heed`) |
|---|---:|---:|---:|---:|
| `cached-get` (1 thread) | 921k · 8.47 µs | 678k · 2.05 µs | 751k · 1.87 µs | **1.87M · 0.71 µs** |
| `cached-get` (8 threads) | 6.48M · 9.87 µs | 5.26M · 1.82 µs | 4.16M · 2.47 µs | **16.16M · 0.55 µs** |
| `cold-get` (8 threads) | 316k · 105 µs | 329k · 93.8 µs | 448k · 96.7 µs | **1.19M** · 163 µs |
| `missing-get` (8 threads) | 12.75M · **0.55 µs** | **16.00M** · 1.21 µs | 6.23M · 2.40 µs | 10.06M · 0.91 µs |
| `scan-full` (pairs/s · whole scan) | 9.75M · 20.9 ms | 7.95M · 25.3 ms | 5.18M · 38.9 ms | **24.25M · 8.55 ms** |
| `insert-random` (keys/s · batch p99) | 317k · 1.10 ms | **820k · 24.5 µs** | 747k · 36.1 µs | 475k · 77.8 µs |
| `insert-sequential` (keys/s · batch p99) | 727k · 0.99 ms | 1.95M · **6.41 µs** | 1.67M · 13.4 µs | **3.66M** · 19.7 µs |
| `mixed-open-loop/write` (64k/s · wait p99) | 63.8k · 69.1 ms | 63.9k · 36.6 ms | 64.0k · 33.0 ms | 63.9k · **28.8 ms** |

*Methods note:* Each engine ran three interleaved rounds; the harness selects the run with median throughput per engine and phase (so p99 and RSS belong to that run rather than independent medians). Blocks are 4 KiB (`xf`'s default is 16 KiB), keys 16 B, half-compressible values 128 B, LSM cache 64 MiB (8 MiB on cold/missing gets), memtables 32 MiB. LMDB runs with `NO_SYNC` + `WRITE_MAP` over the OS page cache (321–325 MiB RSS on cold/missing gets vs. `xf`'s 59 MiB); fjall writes a journal. Insert and mixed phases issue explicit checkpoints every 10,000 batches of 16 writes; throughput includes checkpoints while insert batch latencies exclude them and mixed latencies include queueing. Mixed read p99 at 40k/s was 19.5 µs (`xf`), 7.71 µs (RocksDB), 18.2 ms (fjall), and 1.44 µs (LMDB).

**What this shows honestly:**
- **Reads and memory:** Among the three LSMs, `xf` leads on cached reads (+36% at 1 thread, +23% at 8 threads vs. RocksDB) and full scans (+23% vs. RocksDB, +88% vs. fjall) with the smallest disk footprint (16.3 vs. 20.3–48.8 MiB), lowest `missing-get` (8 threads) p99 across all four engines (0.55 µs, 45.6 MiB disk reads), and lowest peak RSS on cold, missing, and mixed workloads (59–92 MiB). However, `xf`'s cached-read p99 is substantially higher than RocksDB's (9.87 vs. 1.82 µs at 8 threads), and mmap-based LMDB leads overall read throughput where non-crash-safe `NO_SYNC` + `WRITE_MAP` semantics are acceptable.
- **Bulk inserts and checkpoints:** `xf` clearly trails on `insert-random` (317k vs. RocksDB 820k/s), `insert-sequential` (727k vs. 1.95M/s), and `mixed-open-loop/write` p99 (69.1 vs. 28.8–36.6 ms). Explicit checkpoints compact synchronously in `xf` (p50 checkpoint: 96.1 ms random, 75.0 ms sequential, 94.0 ms mixed) and `xf` has no L0 tier to absorb uncompacted writes.

### 8.5 Long-running soak testing and current limits

Every release passes an accelerated two-replica soak (`trial/soak/small.sh all`) that compresses many hours of cycle boundaries, compactions, exports, and process kills into a single pre-release run. On the tagged **`v0.0.7`** commit (`3a348c7`), its two replicas applied **433,229 records** and agreed on all **8,683 roots** both produced, with 0 orphan files and 0 open deleted files; its companion multi-store crash suite ran 452 cases across 1,266 process lifetimes (544 kills, 467,243 records, 126,235 matched roots).

For longer-horizon endurance, earlier pre-release builds also passed a **6-hour LazyFS power-cut soak** (758 simulated power cuts, 1.56M records, all 25,271 common roots equal, 0 errors) and two **24-hour >RAM soaks** (~78 GiB on disk in 16 GiB RAM, ~50M records, ~93–94 kills and 108 power cuts, all 13,747 / 15,083 common roots equal; details in [FAULTS.md](FAULTS.md)).

**Current limits:** No tagged release has completed a fresh 24-hour >RAM soak yet, and `EnvConfig.shared_memtables` has not been benchmarked under `compare/`. Raw ARM replay outputs, per-second CSV timelines, `stagger.patch`, and the four-engine `kv-bench` results live on the [`bench-results`](https://github.com/pcholakov/xf/tree/bench-results) branch (`compare/results/dc4a3a9/nvme-m9gd` and `kv-bench/aed53f6`); `compare/summary.tsv` records the ten replay summary rows, and historical x86-64 engineering runs remain in [compare/FINDINGS.md](../compare/FINDINGS.md).

---

## 9. Claims-to-Evidence Map and Trusted Computing Base

| Claim | How to check it |
|---|---|
| Production code in `engine/` uses no clock, filesystem, or scheduler capability | `engine/package.blood` (`caps: []`) + `blood test engine/` |
| Compaction backlog and per-record logical work stay bounded | `proof/run.sh` (`proof/budget.lean` + 12,000 conformance cases) |
| Publish/export models satisfy their invariants under faults within explored bounds | `blood test engine/tests/publish_order_tests.blood`, `disk/tests/publish_conformance_tests.blood`, `disk/tests/export_conformance_tests.blood` |
| Rule 2 disk exclusion holds across threads and faults | `DiskPermit` (`disk/directory.blood`, `disk/turn.blood`, `gate/rules.blood`), `disk/tests/every_order_tests.blood` & `trial/simulate.sh` |
| Shared `Env` budgets preserve root hashes under memory pressure and simulated crashes | `blood test engine/tests/env_tests.blood`, `engine/tests/metadata_budget_tests.blood`, `disk/tests/env_simulation_tests.blood` |
| Recovery passes exercised Linux power-loss, `fsync` `EIO`, and OS-fault cases | `sudo trial/replay.sh` (`dm-log-writes`), `sudo trial/flakey.sh` (`dm-flakey`), `cd rust && cargo test --release --test os_faults` |
| On-disk format bytes match golden files across x86-64 and ARM64 | `blood test disk/tests/golden_tests.blood` & `.github/workflows/gate.yml` |
| Rust FFI boundary passes panic and fuzz cases under ASan/UBSan | `trial/boundary.sh` & `cd rust && cargo test --release` |
| Partition-replay and `kv-bench` figures in Section 8.2–8.4 | [`compare/summary.tsv`](../compare/summary.tsv) + raw logs, per-second CSVs, `stagger.patch`, and `kv-bench` outputs on [`bench-results`](https://github.com/pcholakov/xf/tree/bench-results) |
| Tagged `v0.0.7` accelerated release soak | `git tag -n99 v0.0.7` & `trial/soak/small.sh all` |

### Trusted Computing Base

1. **The Blood compiler and runtime (`0.0.30`).** Both are pre-alpha. We run native tests, ASan/UBSan boundary checks, and cross-architecture golden tests, while keeping the external log authoritative.
2. **`pkg/verify` and Lean 4.35.** Trusted to check bounded models and proofs.
3. **BLAKE3 collision resistance** for table naming and block/manifest integrity.
4. **Atomic `rename` and durable completed `fsync`.** If a sync reports success without persisting data, the store refuses to open or rolls back within `LogRange` (given surviving files and retained log history); it never silently serves a gap.
5. **The caller follows the six duties in [INTEGRATING.md](INTEGRATING.md):** persist records before `apply`, pass strictly increasing LSNs, trim only through `progress.durable`, replace `RecordTooLarge` with empty batches, write periodic checkpoints, and keep `Operators` deterministic and non-expanding.
