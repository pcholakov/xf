# Transfusion (`xf`): A Deterministic Embedded Key-Value Store

*`v0.0.1` · Benchmarks of engine `09c47fe`, run by `4f5ecfe` · Two 24-hour soaks passed, engines `721945b` and `a8d1c93`.*

## 1. Design Objectives and Thesis

**`xf` is a deterministic, embedded, ordered key-value store for distributed databases and replicated systems.** One guiding principle governs the design: **replicas must converge, and where that costs convenience, we pay it.** The design prioritizes byte-identical replicas, crash safety, and predictable compaction work over peak burst throughput or local convenience.

Most embedded log-structured merge-tree (LSM) stores—such as RocksDB, Pebble, and Badger—buffer writes in memory, flush them into sorted immutable table files (SSTables), and merge tables across levels in background threads (compaction). Because they assume they own durability, they write a write-ahead log (WAL), flush on wall-clock or memory thresholds, and schedule compaction independently on each node.

A replicated state machine—such as a consensus group under Raft, Paxos, or Viewstamped Replication—already has a durable, ordered log whose entries carry monotonically increasing log sequence numbers (LSNs). Running a conventional LSM-tree underneath it introduces three costs:

1. **Divergent physical layouts.** Background compaction can produce different table files and stall at different times on replicas holding the same logical state. Comparing replicas or shipping incremental state then requires extra machinery above the store.
2. **Compaction debt and fragile back-pressure tuning.** Conventional LSM-trees absorb write bursts by letting background compaction lag behind up to configured L0 and pending-byte caps. Tuning those slowdown triggers and rate limiters for a given disk and workload is difficult; when a burst lasts longer than expected, writers pay the accumulated debt all at once at a stall cliff.
3. **Duplicate durability.** The caller logs and replicates every write, yet the store maintains its own WAL, recovery path, and local file numbering.

**`xf` makes table layout and cycle boundaries deterministic.** Written in [Blood](https://github.com/anomalyco/blood), with a C interface (`embed/`) and a thin Rust binding (`rust/`), it takes ordered log records tagged with strictly increasing LSNs and turns them into immutable, content-addressed tables on disk.

Four properties define the design:

- **Byte-identical replicas.** Two stores with the same configuration and operator implementations that apply the same records build identical tables and identical root hashes—regardless of thread scheduling, batching, local readers, cache size, helper threads, or crash points.
- **Self-governing back-pressure with no tuning knobs.** Compaction runs in fixed slices on a schedule set purely by the log, paying each cycle's work on time instead of accumulating debt. If a helper thread or disk falls behind, `Store.is_waiting` paces the writer immediately. A machine-checked proof in Lean 4 establishes that the per-cycle budget clears each level faster than records fill it, for every valid configuration and any key distribution.
- **Content-addressed roots.** Every table's filename is the BLAKE3 hash of its tail (index, Bloom filter, footer), and the index hashes every block. One mechanism gives end-to-end corruption detection, O(1) replica comparison, and incremental exports.
- **One log, clean recovery.** `xf` keeps no separate WAL. The caller's log is the only log: `apply` returns before a record reaches disk, `lsn_durable` reports what survives a crash, and restart replays every record after `lsn_durable`.

### Where `xf` fits—and where it doesn't

`xf` is intentionally narrow, and many real systems should **not** use it:

- **Good fit:** Replicated state machines with one ordered log per store that replay committed records after a crash—for example, Raft/Paxos/Viewstamped Replication state machines, partitioned tablet or region stores, and replicated coordination metadata.
- **Needs a buffer above the engine:** Systems that apply uncommitted state speculatively and may need to undo recent writes (for example, stream processors or storage servers that keep uncommitted suffixes in memory). `xf` applies only committed records and has no internal undo path.
- **Poor fit:** Multi-log shared-store layouts (where thousands of independent consensus groups share one local storage engine), historical time-travel page servers that read arbitrary past LSNs, and non-replicated local caches that want unlogged writes or local flushes.

### What `xf` explicitly gives up

These guarantees are not free. Adopt `xf` only if your caller accepts six constraints:

- **No local, unlogged writes.** Every write that must stay consistent with replicated state—including index backfills and online migrations—must travel through the log.
- **No local `flush()` or `checkpoint()`.** Ending a cycle on one node would diverge its root from other replicas. Checkpoints are log records.
- **Deterministic, non-expanding merge operators.** Operators must obey associativity and a length law: a merge result may not outgrow its inputs together.
- **Fixed-version protocol.** Anything that changes stored bytes—config limits, operator versions, compression format—must switch at an agreed LSN in the log, not on process restart.
- **No burst debt.** Because `xf` pays each cycle's compaction on schedule instead of accumulating debt, it applies back-pressure sooner rather than absorbing long bursts—so initial bulk fill runs roughly half as fast as RocksDB today.
- **Early compiler in the TCB.** Blood (`0.0.23`) is pre-alpha. When sufficient log history or a usable export remains available, a store can rebuild from it, which limits blast radius—but Blood remains part of the trusted computing base.

---

## 2. Determinism by Construction

Many systems claim determinism by convention and break it by accident: a hash map iterates in random order, a cache miss changes compaction timing, or a reader pins an SSTable and alters a merge decision.

`xf` splits cleanly into two packages to make non-determinism unrepresentable in the core:

| Package | Role | Allowed effects |
|---|---|---|
| `engine/` (`xf`) | State machine: memtables, pacing, compaction planning, merging, snapshots, block cache, table format | `caps: []` — no clock, no randomness, no filesystem, no threads. Touches files only through the `TableFiles` service. |
| `disk/` (`xf.disk`) | Durability: directory locking, write/sync ordering, `fsync` failure handling, recovery, open-file cache, exports | `caps: [.Fs]` + FFI for `fsync` (`disk/sync_once.blood`) and for hints to read ahead (`disk/read_ahead.blood`). |

Blood's effect system enforces the boundary at compile time. Every test of `engine/` runs without providing a clock, RNG, or OS filesystem; adding a clock read anywhere in `engine/` stops the package from compiling.

Inside `engine/`, three design choices keep local state from leaking into stored bytes:

1. **Budgets count logical entry bytes, never compressed file bytes.** Each entry counts as `9 + key.len + body.len` bytes (`ENTRY_HEADER_BYTES`). A future change to compression or local caching cannot shift cycle boundaries.
2. **Snapshots pin old tables instead of embedding MVCC versions in tables.** Keeping old versions inside SSTables (as RocksDB does) lets local reader timing change compaction output. In `xf`, snapshots hold references in `ReadState` (`engine/read_state.blood`), bounded by local memory and disk caps (`LocalOptions`); old snapshots expire with `SnapshotTooOld` rather than altering any table.
3. **Deterministic in-engine encoding.** `TableBuilder`, `BlockBuilder`, and the LZ4 compressor (`engine/compress.blood`) live inside `engine/` with no external C compression library. The in-engine encoder produces deterministic bytes, and the decoder validates block structure and output length (including rejecting a non-zero match-length nibble in the final token, `9ded860`).

### Why Blood

Writing a storage engine in an early-stage language is a deliberate trade. Blood combines compile-time restrictions with runtime contracts and allocation-budget tests, without mock boilerplate:

1. **Capability-enforced determinism (`caps: []` + `needs`).** `engine/` cannot read a clock, draw random bytes, or open a file; any attempt fails compilation.
2. **Effect layers (`SyncOnce`, `MemoryOnly`, and fault simulation).** Effect layers replace filesystem operations in tests and specialize sync behavior in production: `disk/sync_once.blood` overrides only `Fs.sync` in ten lines (forwarding the rest with `..`) so Linux `fsync` never retries `EINTR`; `disk/store.blood` runs `get_in_memory` and `visit_in_memory` over a `MemoryOnly` layer that returns `WouldBlock` without requesting `std.sys.Fs`; and crash/fault tests run the same `xf.disk.Store` over `Turns.Disk` and `Nemesis`.
3. **Linear capabilities (`linear` types + `DiskPermit` + `errdefer`).** `Store`, `Snapshot`, `Scan`, `Loan`, `Export`, `Directory`, and `DiskPermit` are `linear`: forgetting to release a snapshot, close a store, or return a lent compaction job does not compile. When a store becomes multi-threaded, `Directory.share` consumes the initial `DiskPermit` linearly (`disk/directory.blood`). From that point on, types restrict access to write permits to `take_turn`, where a runtime lock (`DiskLock`) serializes mutations and a stored `state.failure` rejects all writes after the first I/O error:

   ```blood
   pub linear struct DiskPermit { priv dir: str }

   pub fn Directory.share(move d: Directory) -> (SharedDirectory, DiskTurn) {
       let Directory { path, lock, permit } = move d
       DiskPermit.drop(move permit) // Exclusive startup permit gone for good.
       (SharedDirectory { path, lock }, DiskTurn.new(path))
   }
   ```

4. **Refinement types, runtime contracts, and trapping arithmetic.** Cycle progress is `type Progress = u64 where self <= PROGRESS_FULL` (`engine/config.blood`); free functions carry runtime `requires`/`ensures` contracts; assertions stay active in release builds; and plain integer arithmetic traps on overflow instead of wrapping silently in offset or budget math.
5. **Deterministic `@budget` runtime traps.** `engine/tests/allocation_tests.blood` checks allocations, buffer copies, and machine-independent instruction steps when hot-path tests execute (`@budget(max_heap_allocs: 0, max_buffer_copies: 0, max_steps: 200_000)`), catching accidental copies or algorithmic regressions without noisy timing benchmarks.
6. **In-language model checking and refinement (`pkg/verify`).** Bounded state-space exploration (`explore`), code-to-model refinement (`refine`), and concurrent linearizability checks (`linearizable`) live in Blood beside the production code (`disk/tests/publish_conformance_tests.blood`, `disk/tests/lifecycle_conformance_tests.blood`), so protocol models cannot silently drift from the implementation.

---

## 3. Cycle-Scheduled Compaction and the Backlog Proof

### One cycle

Writes accumulate in an active memtable until one of three deterministic triggers fires:

- the cycle receives `memtable_bytes_max` logical bytes (32 MiB in `Config.default()`),
- the cycle reaches `cycle_records_max` records (65,536), or
- a record sets `is_checkpoint = true`.

When a cycle ends, its memtable freezes and the next cycle begins immediately. At most one unpublished root may wait; a record that would end the *next* cycle before the prior root is durable publishes that root first.

```mermaid
flowchart LR
    R["Cycle n: records"] --> AM["Active memtable n"]
    AM -->|"cycle ends"| FM["Frozen memtable n"]
    FM -->|"Cycle n+1: 0 to 1/16"| FL["Flush table n (defines root n)"]
    FL -->|"1/16 to 1/2 (First half)"| H1["flush n -> L1, L2 -> L3, L4 -> L5"]
    H1 -->|"1/2 to 1 (Second half)"| H2["L1 -> L2, L3 -> L4"]
```

Splitting each cycle into odd and even halves ensures no level acts as both source and target in the same half. All jobs in a half are independent and depend only on the prior root.

### Pacing and lending work to a helper thread

Each record advances a cycle's `Progress` from `0` to `65,536`. A store without a helper thread does its share of flushing or compaction inline after each record—plus a 2× lead (`LEAD = 2`, capped at `record_ahead_max` per record) so a sudden checkpoint finds less work remaining. A checkpoint record finishes the rest of its cycle's compaction synchronously, so its cost grows with the cycle—up to 10–11 seconds in the 24-hour soak at 78 GiB per replica—which callers should factor in when choosing checkpoint frequency.

To keep I/O and CPU off the apply thread, a caller can lend the current flush or compaction half to a helper thread via `Store.lend` / `Loan.advance` / `Store.take_back` (`Store::start_helper` in Rust). Because each output becomes visible only at its fixed cycle progress (`PROGRESS_FLUSH`, `PROGRESS_HALF`, or cycle end), lending work **never changes a root hash**. If the helper falls behind, `Store.is_waiting` paces incoming records smoothly across the remaining cycle instead of stalling one record at the boundary.

### Proving the backlog stays bounded

**The proof bounds logical compaction work, not elapsed wall-clock time.** A fixed work budget per cycle keeps compaction debt-free without rate-limiter tuning, but creates a danger: what if the budget runs out before a level sheds what it just received? Then the level grows forever.

`engine/plan.blood` selects which tables move down from a level above its limit (or above its dynamic share of the deepest populated level, which prevents tombstones from piling up in upper levels):

1. Group adjacent tables until each group (except possibly the last) holds at least half of `table_bytes_max`.
2. Repeatedly pick the group with the lowest overlap-to-size ratio in the level below (breaking ties by lowest key), stopping when the level meets its goal or the next group would exceed `level_work_max`.
3. If the store outgrows its configured capacity, `Config.grown_for` raises the effective growth factor to the smallest value that fits the deepest level, scaling intermediate limits and budgets proportionally.

**Why grouping matters (a bug the proof caught).** Early `plan.blood` scored individual tables. While proving the bound in Lean 4, we found an adversarial counterexample (`a4cd7a3`): many tiny tables in level $k$ can all overlap the same full-sized table in level $k+1$. Scoring alone charged each small table for the entire large table below, exhausting `level_work_max` while shedding almost nothing. Grouping small neighbors to at least `table_bytes_max / 2` bounds boundary-sharing overhead across the whole level to at most `2 * level_bytes` (`Budget.groupsFrom_overlap` in `proof/budget.lean`).

`proof/budget.lean` (~1,000 lines, checked in `gate/run.sh` whenever `plan.blood`, `config.blood`, or `store.blood`'s budget rules change) proves for every configuration accepted by `Config.validate` and any key distribution:

- While a store does not shrink, levels $1 \dots n$ end every cycle within the sum of their limits plus one flush per two levels.
- When a store shrinks from a larger grown factor, levels stay within a bound derived from the peak growth factor and drain back to their targets.
- **Per-record work bound (`801254e`):** no single record in a cycle reads more compaction work than what falls due with it (or its allowed work-ahead, if larger) plus two entries (`Config.record_work_max`), which `apply` asserts at runtime even on cycle-ending records.

Because Lean verifies a mathematical model rather than Blood bytecode, `proof/run.sh` cross-checks the Lean model's limits, goals, due work, and chosen table groups against `engine/plan.blood` and `engine/config.blood` on 12,000 random test cases.

---

## 4. Storage Format, Reads, Filters, and Exports

A table (`XFT3`, `engine/table.blood`) is one immutable file:

```mermaid
flowchart LR
    B["Compressed blocks (block 0 .. block n)"] --- IDX
    subgraph TAIL["Table tail (BLAKE3 hash = 64-hex.table filename)"]
        direction LR
        IDX["Block index: (block hash, end, low key)*"] --- BF["Split-block Bloom filter (10 bits/key, 32 B blocks)"] --- FT["Footer (12 B)"]
    end
```

- **Tail-hashed naming.** The filename is the BLAKE3 hash of the tail (index + filter + footer). Because the index stores the 32-byte BLAKE3 hash of each compressed block, the filename cryptographically commits to every byte of the file—yet a point read fetches and verifies **one block** without reading the rest. Unlike a short per-block CRC, this catches a valid block read from the wrong offset or a stale table.
- **Prefix-compressed blocks with LZ4.** Keys share prefixes within each 16 KiB target block, resetting every 16 entries (`RESTART_INTERVAL = 16`) for binary search. Blocks compress with an in-engine LZ4 encoder (`engine/compress.blood`) whenever compression saves at least 1/8th. Before dropping the uncompressed bytes, `BlockBuilder` decompresses every block and asserts byte equality (`check_packed`) so a compressor bug traps immediately rather than corrupting durable state.
- **Reads and verified S3-FIFO block cache.** Table indexes and Parquet-style split-block Bloom filters (10 bits/key, ~1% false positive rate) stay in memory, so a point lookup reads at most one block from the flush table and one per level—and usually none from a table that lacks the key. The fixed-budget S3-FIFO block cache (`engine/cache.blood`) sits *above* hash verification and keys entries by block hash, so it never caches unchecked bytes and cannot return a stale block after a table is rebuilt. Its admission and eviction policy reduces cache pollution from scans.
- **Bottom-only compaction filters.** Compaction drops values rejected by `Operators.keep` only at the bottom level, so an older value from a deeper level can never resurface. Reads apply `keep` too, so compaction timing is never visible to callers.
- **Exports and import.** One content-addressed mechanism covers roots, exports, and bootstrapping new replicas (`disk/export.blood`). `Store.export` places a non-expiring hold on the published root (at most one active hold per store) and copies only the tables the destination lacks, followed by the manifest. `Store.import` verifies every byte against the trusted root hash before replaying the rest of the log.
- **Golden format pins.** `disk/golden/` keeps real stores and exports for each format version (`XFM3-XFT2` through `XFM5-XFT3`). Any accidental byte change fails `golden_tests.blood` on both x86-64 and weekly ARM64 CI.

### Key design choices and alternatives considered

| Choice in `xf` | Alternative rejected | Why |
|---|---|---|
| Flush at the end of every cycle | Keep the frozen memtable only in memory (as TigerBeetle does) | One extra write per byte buys a durable root covering every record in the cycle and a single recovery path |
| End cycles by bytes, record count, or checkpoint record | Fixed number of records per cycle | Callers write variable-sized records; a fixed count alone does not bound memory |
| Snapshots pin existing tables (`LocalOptions` bounds) | Keep old versions inside SSTables (as RocksDB does) | Local reader timing would change compaction output and break replica convergence |
| Content-named tables (`<blake3>.table`) | Sequential file numbers | One primitive gives end-to-end verification, O(1) replica comparison, and incremental exports |
| Apply `keep` filter only at the bottom level | Filter at every level | Dropping a value in an upper level could expose an older version underneath |
| Whole-store manifest file | Append-only manifest changelog | One small file to hash, sync atomically, copy on export, and compare across replicas |

---

## 5. Crash Consistency, `fsync` Failures, and the Verification Ladder

### The storage contract (`docs/FAULTS.md`)

On Linux (ext4 and XFS), a failed `fsync` marks dirty pages clean in the page cache (Rebello et al., USENIX ATC 2020). A second `fsync` can return `0` without writing the lost data, and a restarted process can still read the unsynced manifest from the page cache and mistake it for durable.

Ten rules in `docs/FAULTS.md` close these failure modes. Four deserve highlighting:

1. **Strict publish order (Rule 1):** Write and `fsync` table pieces to `new` → rename `new` to `<hash>.table` → `fsync(dir)` → write `manifest.new` and `fsync` → rename to `manifest` → `fsync(dir)` → only then advance `lsn_durable` and delete old tables.
2. **Never retry a failed or interrupted `fsync` (Rule 2):** Every file mutation on a store is a method of a non-copyable `DiskPermit` (`0a0b9a8`), which `gate/rules.blood` forbids minting outside `disk/directory.blood`. Once multi-threaded, `take_turn` acquires the runtime `DiskLock`, checks `state.failure`, and lends a permit only if no prior I/O error has occurred; the first error poisons `state.failure` so neither writer nor helper touches disk again. Because Blood's `std.os.sync` retries `EINTR` internally, `disk/sync_once.blood` invokes Linux `fsync` directly and treats `EINTR` as a stop-the-store failure.
3. **Never trust a visible manifest or leftover table on open (Rules 3 & 4):** `Store.open` validates the manifest against the caller's `LogRange` (`trimmed..=highest`), checks every table's tail, **rewrites and re-syncs the manifest** before deleting leftovers, and never reuses an existing table file on write.
4. **Recover from a full disk (Rule 10):** A pre-allocated, zero-filled `reserve` file matches the manifest size. Opening on a 100%-full disk deletes `reserve`, republishes the manifest into that space, deletes leftovers, and recreates `reserve`.

### The six-tier verification ladder

Every layer catches bugs the layers below it miss:

| Tier | Mechanism | What it covers |
|---|---|---|
| 1. Compile-time + static gate | Blood effects (`caps: []`), `linear` types & `DiskPermit` scoping (`0a0b9a8`), `enum Phase`, `const` asserts, one-way module DAG (`gate/layers.tsv`) | Determinism, resource leaks, permit access control, illegal phase transitions, acyclic layering |
| 2. Deductive proof | Lean 4 (`proof/budget.lean`) + 12,000-case conformance | Compaction backlog stability and per-record work bound (`Config.record_work_max`) for all valid configs |
| 3. Bounded models + conformance | `pkg/verify` (`publish_order`, `export_order`, `log_contract`, `root_lifecycle`, `adoption`) + code replay | Protocol state machines (223–11,111 states) and code-to-model conformance |
| 4. Deterministic simulation | Seeded single-thread turn scheduler (`Turns.Lock`, `Turns.Disk`, `Nemesis` with `fsync` amnesia, `EMFILE`, `EROFS`, `EINTR`, short reads/writes, random `readdir` order, zeroed/swapped/truncated files, and hung syncs) + bounded exhaustive `every_order_tests` | 60,000+ multi-thread fault/crash/export seeds; linearizable reader histories; in-memory reads during hung `fsync` |
| 5. Mutation, fuzzing + runtime budgets | 1,034+ mutants across every `engine/` and `disk/` file (`gate/mutants.blood`); coverage fuzzers (`trial/fuzz.sh`); hot-path `@budget` allocation/copy/step traps (`92061b3`); 40,000 ASan/UBSan C-boundary seeds (`trial/boundary.sh`); safe Rust model test (`rust/tests/model.rs`) | Test-suite blindness, untrusted input decoding, hot-path regressions, FFI safety |
| 6. Real Linux filesystems | LazyFS kills (180 lives, 842 exports); `dm-log-writes` flush-by-flush + sector-tear replay on stores and imports (`9e75691`) across ext4/XFS/Btrfs; `dm-flakey` failed syncs (270 failures across ext4/XFS/Btrfs); multi-day two-replica soak (`trial/soak/`) | Kernel page-cache, journal, and `EIO` behavior |

### Real bugs caught along the way (`gate/bugs.tsv`)

A verification suite earns trust only when it catches real bugs. `gate/bugs.tsv` pins every bug found after its commit to a permanent regression test. Selected examples:

| Found by | Bug | Root cause |
|---|---|---|
| Fault sweep (`707a1c7`) | Failed `create` could lose the whole store on a later power loss | Reused a directory whose own name had never reached disk after a failed parent sync |
| Lean proof (`a4cd7a3`) | Compaction budget exhausted while level grew without bound | Small tables scored individually each paid for the same large table below |
| Fuzzing (`a1b181d`) | Delete write with non-empty body silently accepted | `batch_of` dropped the body instead of rejecting malformed input |
| Review (`9ded860`) | 16 distinct compressed blocks decoded identically | LZ4 decompressor ignored match-length nibble in final token |
| Review (`b99cfcf`) | `apply` stalled up to 0.7 s on 60,000-operand key | `ReadState.find` / `chunk` ran user merge operators while holding the global read/write mutex |
| Review (`8a7b167`) | Quiet-log checkpoint never published by helper | Rust `Store::apply_encoded` handed work to the helper *before* `apply`, never *after* |
| Review (`9c2f72b`) | `TransactionScan::current()` panicked or read wrong batch after error | Cached byte offset into `Scan::lent` survived a failed refill |
| Fault tests (`d94eb1c`, `e4b8183`) | `apply` still touched disk even when a helper thread kept up | Flush completion started compaction on the writer thread, and the first record after publish listed the directory |

We also test the test suites themselves by planting bugs: `faulty_disk_tests` catches 24 of 24 storage-rule mutants, `dm-log-writes` catches 4 of 5 missing-sync mutants on all three filesystems, and the Rule 2 simulator catches all 3 unlocked-step mutants within 215 seeds.

---

## 6. Engineering Discipline, Mechanical Ratchets, and Prior Art

`xf` builds on deterministic compaction, simulation, fault injection, and cache designs documented in [CREDITS.md](../CREDITS.md): TigerBeetle's deterministic LSM compaction and TigerStyle, FoundationDB's single-thread deterministic simulation, Jepsen's adversarial fault injection, Aeron's mechanical sympathy and allocation discipline, Rebello et al.'s `fsync`-failure rules, S3-FIFO caching, Parquet split-block Bloom filters, and Ousterhout's design principles.

In that sense, `xf` is also an experimental testbed for a practical question: **when coding agents write most of the day-to-day code, can mechanical ratchets and layered verification sustain high engineering rigor continuously?**

### Turning prose standards into failing gates

Git hooks run [`gate/run.sh`](../gate/README.md) before every commit and push for structural, layer, link, density, surface, recursion, and commit checks; the gate program itself has negative tests in `gate/gate_tests.blood`. Mutation testing (`gate/mutate.sh`) and the 16-minute self-judging soak (`trial/soak/small.sh`) are run by hand, with the small soak run before each release:

| Ratchet | Where it lives | What it blocks |
|---|---|---|
| One-way module DAG | `gate/layers.tsv`, `gate/layers.blood` | Upward or cyclic imports across the 18 layers of `engine/`, `disk/`, and `embed/`, plus undocumented source files in any package `README.md` |
| Public surface & file length | `gate/surface.tsv` | Exceeding the cap on total public items or longest non-test file; raising a cap needs a `Checks:` line, and caps are lowered by hand when code simplifies |
| Assertion density | `gate/density.tsv` | Letting release-active assertion density fall below the floor per 100 non-trivial functions (`engine` ≥ 40, `disk` ≥ 39, `embed` ≥ 12) or packing multiple conditions into one `assert` |
| Allocation & step budgets | `gate/allocating.tsv`, `@budget` | Introducing a new allocating function in `engine/` or breaking zero-allocation / zero-copy / step budgets on hot-path functions |
| Structural & safety rules | `gate/rules.blood`, `gate/run.sh` | Functions over 70 executable lines (tests included), recursion of any cycle length (`blood show --callers`), unchecked narrowing casts, unmarked visibility, or minting a `DiskPermit` outside `disk/directory.blood` |
| Anti-weakening commit check | `gate/commit.blood` | Removing or relaxing an assertion, lowering a test count/threshold, or adding a mutation survivor without an explicit `Checks:` explanation in the commit message |
| Bug ledger & mutation pins | `gate/bugs.tsv`, `gate/survivors.tsv` | Losing a regression test for a historical bug (25+ pinned entries) or letting a documented mutation survivor drift from its source line |
| Accelerated soak & allocation ratchet | `trial/soak/limits.tsv`, `trial/soak/small.sh`, `trial/soak/planted.sh` | Memory growth, orphan files, FD leaks, or checkpoint write regressions across 17 hours' worth of cycles in 16 minutes—verified by planted faults (run before each release) |

### Independent review and limits

Mechanical gates pair with independent review across multiple models and human design oversight: architecture changes, FFI boundaries, and simplifications are challenged by reviewers that did not write the code, and findings turn into new tests or stricter ratchets rather than one-off notes.

The gates check specified rules. The Lean proof covers a mathematical model, and conformance tests compare selected cases with the implementation; fast simulations do not replace real Linux filesystems, external workload calibration, or human judgment about what to delete. Confidence in `xf` rests on making every claim reproducible (Section 9) and reporting the full measurements objectively (Section 8).

---

## 7. Embedding Beyond Blood

`embed/` exports a C ABI over boxed Blood handles (`std.hot`), with in-place operator buffers and zero-copy read lending via `xf_host_lend`. The boundary contains Blood traps (`XF_TRAPPED`) and host operator panics without unwinding across C; a trapped handle remains unusable and allocated until process exit. A thin Rust binding (`rust/`) wraps that ABI in borrow-checked `Snapshot` and `Scan` handles that lend slices directly from Blood's memory and run an optional helper thread. See [C_API.md](C_API.md) for handles, wire formats, lifetime rules, and measured FFI overhead (`+8` to `+25` ns on reads).

---

## 8. Evaluation

To evaluate `xf` against a realistic log-backed workload rather than synthetic random keys alone, we replay a recorded workload modeled on [Restate](https://restate.dev)'s partition store (`compare/`, used purely as a familiar reference workload with no adoption or endorsement implied): ~900 bytes per log record, 200,000 retained completed requests (~10 KiB each, ~1.1–1.2 GiB compressed), mixed point lookups, range scans, merge operators, and read-your-own-writes transactions.

All single-store and 24-store tables below compare `xf` at `09c47fe` (with a helper thread) against RocksDB `11.14.0` (LZ4 on upper levels, Zstd on the bottom level) on the same AWS `i7i.4xlarge` (ext4 on local NVMe and on 16,000-IOPS / 500-MiB/s gp3 EBS, both disks in use; 1 GiB total cgroup memory limit per store for 1 store, 24 GiB total for 24 stores, process memory plus Linux page cache included). All figures are single runs ([compare/FINDINGS.md](../compare/FINDINGS.md), [compare/waits.tsv](../compare/waits.tsv)). In every pair of runs, both engines return identical reads and end with identical contents.

Blood `0.0.22` compiled `xf` for these runs; `0.0.1` pins `0.0.23`, which takes 1.9% more instructions per record and ran 3.5% slower on an in-memory store ([TOOLCHAIN.md](TOOLCHAIN.md#blessed-tools)). `0.0.1` also has a memtable in 1 MiB slabs, which these runs do not: it takes less memory and time per write ([STATIC_MEMORY.md](STATIC_MEMORY.md)). And its scans ask the disk for the next two blocks of every level at once ([compare/FINDINGS.md](../compare/FINDINGS.md#scans-from-disk)).

### Single store: settled throughput and resource cost (`09c47fe`, 8,000,000 records, 2 records/tx)

| Metric | NVMe (`xf`) | NVMe (RocksDB) | EBS (`xf`) | EBS (RocksDB) |
|---|---:|---:|---:|---:|
| Throughput, all 8M records (rec/s) | **20,000** | 18,200 | **11,300** | 9,100 |
| Throughput, incompressible values (rec/s) | **15,400** | 13,700 | **6,100** | 5,100 |
| CPU time after fill, all threads (s) | **492** | 714 | **533** | 771 |
| Write amplification (bytes written / received) | **4.3×** | 5.8× | **4.3×** | 6.4× |
| Disk reads (GiB) | **14** | 43 | **14** | 41 |
| Files on disk, average / peak (GiB) | **1.1 / 1.2** | 1.3 / 1.7 | **1.1 / 1.2** | 1.1 / 1.6 |
| Peak process RSS (MiB) | 307 | **282** | 308 | **264** |
| Initial store fill time (s) | 122 | **66** | 174 | **71** |

`xf` reads faster (scans: 166 s vs. 209 s on NVMe; gets: 71 s vs. 137 s) and commits more slowly (141 s vs. 60 s) because `apply` paces to its helper thread instead of building compaction debt. After fill, `xf` uses 31% less CPU and reads a third as much from disk.

### Single store: arrival-to-commit latency (`09c47fe`, p99 / p99.9 / max, ms)

| Open-loop arrival rate | NVMe (`xf`) | NVMe (RocksDB) | EBS (`xf`) | EBS (RocksDB) |
|---|---:|---:|---:|---:|
| 1,000 rec/s | 0.7 / 1.4 / 3.8 | **0.7 / 1.1 / 1.9** | 1.9 / 4.7 / 20 | **2.0 / 3.5 / 13** |
| 1,000 rec/s, incompressible values | 1.1 / 1.9 / 4.5 | **0.9 / 1.5 / 3.4** | 4.8 / 12 / 39 | **2.6 / 5.8 / 30** |
| 4,000 rec/s | **0.9 / 2.0** / 14 | 1.2 / 2.2 / **6.3** | **5.4** / 134 / 164 | 36 / **64 / 84** |

At full speed over 4,000,000 transactions (2 records/tx), the slowest transaction took **6.9 ms** in `xf` vs. **3.1 ms** in RocksDB on NVMe, and **18 ms** vs. **19 ms** on EBS (and at most 45 ms during fill). On EBS at 4,000 rec/s, all ten slowest `xf` transactions landed in the first second after fill while the disk was still busy; RocksDB's waits spread across the run, raising its p99 to 36 ms vs. `xf`'s 5.4 ms.

### Multi-store contention: 24 partitions on 16 CPUs, 24 GiB RAM (`09c47fe`, staggered)

Modeling a multi-shard node, 24 staggered stores share 16 CPUs and 24 GiB of RAM including Linux page cache ([compare/FINDINGS.md](../compare/FINDINGS.md#many-partitions), 2 records/tx at full speed, 32 records/tx paced):

| Metric | `xf` | RocksDB (shared DB) | RocksDB (split DBs) |
|---|---:|---:|---:|
| NVMe throughput, 48M rec (k rec/s, raw / with deferred compaction) | **206 / 206** | 59 / 53 | 196 / 164 |
| EBS throughput, 24M rec (k rec/s, raw / with deferred compaction) | 91 / 91 | 57 / 48 | **164 / 136** |
| NVMe fill time (s) / CPU after fill (s) | 292 / **3,670** | 696 / 5,760 | **285** / 3,780 |
| NVMe peak process memory (GiB) / files at end (GiB) | 6.2 / 26 | **2.9 / 19** | 3.1 / 20 |
| NVMe latency @ 96k rec/s total (p99 / p99.9 / max, ms) | **0.6 / 1.5 / 11** | falls behind by 5 s | 4.6 / 10 / 35 |
| NVMe latency @ 24k rec/s total (p99 / p99.9 / max, ms) | 0.5 / 0.7 / 3.8 | 0.5 / 1.4 / 7.8 | **0.4 / 0.5 / 1.8** |
| EBS latency @ 24k rec/s total (p99 / p99.9 / max, ms) | 1.1 / 2.1 / 15 | 0.5 / 1.3 / 7.3 | **0.4 / 0.5 / 8.1** |

- **On NVMe, `xf` leads once deferred compaction counts** (206k vs. 164k split and 53k shared) and delivers the lowest tail latency at 96k rec/s (**0.6 / 1.5 / 11 ms** vs. **4.6 / 10 / 35 ms** for split RocksDB; shared RocksDB serializes batches containing merge operands through one writer queue and falls 5 seconds behind).
- **On EBS (91k vs. 164k raw / 136k with deferred compaction):** `xf` saturated the EBS volume (93% disk busy) for two reasons: (1) under the 24 GiB total memory limit (process memory plus Linux page cache), `xf`'s per-store memtables and block caches (6.2 GiB RSS vs. 3.1 GiB in split RocksDB) and LZ4-only files (26 GiB vs. 20 GiB with bottom-level Zstd) leave less page-cache space for `xf`'s files, spilling ~8 GiB of the working set onto gp3 EBS while split RocksDB fits inside page cache; and (2) over 1M records per partition, RocksDB still defers deeper compaction (3.3× write amp vs. `xf`'s steady-state 4.2×).
- **Lockstep cycles:** Running all 24 stores in lockstep rather than staggered causes synchronized cycle ends on EBS, raising `xf` p99.9 to 88–134 ms (`55f17e2`).

### Large store (>RAM: 8–9 GiB on disk, 1 GiB cgroup RAM)

Measured on earlier commits (`55f17e2` for 10M/4M records, `f820499` for 25M records) with 2,000,000 retained completed requests—eight times larger than total memory including page cache ([compare/FINDINGS.md](../compare/FINDINGS.md#a-store-larger-than-memory)):

| Metric | NVMe (`xf`) | NVMe (RocksDB) | EBS (`xf`) | EBS (RocksDB) |
|---|---:|---:|---:|---:|
| Throughput (rec/s, 25M NVMe / 4M EBS) | 6,920 | **7,150** | 1,850 | **2,390** |
| Throughput, incompressible values (rec/s) | **6,210** | 5,870 | 1,730 | **1,950** |
| CPU time, 25M NVMe (s) | **2,400** | 3,710 | — | — |
| Write amplification / disk reads, 25M NVMe | **5.6× / 324 GiB** | 10.0× / 563 GiB | — | — |
| Latency at 1,000 rec/s (p99 / p99.9 / max, ms) | 3.0 / 4.7 / 12 | **2.3 / 3.1 / 5.2** | 45 / 84 / 133 | **15 / 28 / 50** |

On NVMe, `xf` stays level with RocksDB while cutting CPU by 35%, write amplification by 44%, and disk reads by 42%. On EBS, RocksDB is 29% faster (and waits less at 1,000 rec/s) because `xf`'s scans fetched one block at a time per level in these commits, and whole-key Bloom filters do not skip empty prefix scans (1.1 ms vs. 0.6 ms per scan).

### Day-long soaks with more data than RAM

`trial/soak/` ran two replicas against each other for 24 hours, twice: on engine `721945b`, and on `a8d1c93` with Blood `0.0.23`. In the second run, each replica applied **50.8 million records** and ended with 78 GiB of files, while both shared 16 GiB of RAM.

- **Correctness:** all **15,083 roots** that both replicas defined were equal, every read was right (545 million gets, 180 million scans), and a last scan over all data agreed in both.
- **Faults:** 93 kills, 108 power cuts, and 5 rebuilds of a replica from an export. Each time, the store came back with all that it had called durable.
- **Latency:** p99 stayed at about 6 ms per record from the sixth hour to the last. The slowest record took 9.8 s, at a checkpoint, which finishes the cycle's compaction synchronously.
- **Memory:** a process grew by about 150 MiB per hour at 570 records/s, to 4.4 GiB at most, and a restart reset this. Nothing leaked: many small table-index allocations fragmented Blood's allocator. In `0.0.1` each index is one buffer. In the 16-minute soak that allocator now holds 26 MiB at the end instead of 364.

The first run gave the same picture: 48.7 million records and 13,747 equal roots ([FAULTS.md](FAULTS.md#days-with-more-data-than-memory)). The engine of `0.0.1` is newer than both. What changed since, mainly the memtable, which is now a B+ tree in slabs, the table indexes, how scans read from disk, and how a loan that comes back unfinished is handled (`7f03ab9`, `c6945c3`), is covered by tests, simulation, mutation runs and the 16-minute soak, not by these two.

---

## 9. Claims-to-Evidence Map and Trusted Computing Base

| Claim | How to check it |
|---|---|
| Engine cannot reach clock, RNG, or OS I/O | `engine/package.blood` (`caps: []`) + `blood test engine/` |
| Compaction backlog and per-record work stay bounded | `proof/run.sh` (`proof/budget.lean` + 12,000 conformance cases) |
| Publish/export protocols hold under 3 faults | `blood test engine/tests/publish_order_tests.blood` & `disk/tests/publish_conformance_tests.blood` |
| Rule 2 disk exclusion holds across threads and faults | `DiskPermit` (`disk/directory.blood`, `gate/rules.blood`), `disk/tests/every_order_tests.blood` & `trial/simulate.sh` |
| Survives real Linux power loss and `fsync` `EIO` | `sudo trial/replay.sh` (`dm-log-writes`) & `sudo trial/flakey.sh` (`dm-flakey`) |
| Format bytes match across versions and ARM64 | `blood test disk/tests/golden_tests.blood` & `.github/workflows/gate.yml` |
| Rust FFI boundary is memory-safe under panics/fuzz | `trial/boundary.sh` (ASan + UBSan) & `cd rust && cargo test --release` |
| Every `engine/` and `disk/` file survives mutation analysis | `gate/mutate.sh` + `gate/survivors.tsv` |

### Trusted Computing Base

Every guarantee rests on five assumptions:

1. **The Blood compiler and runtime (`0.0.23`)**, pre-alpha; mitigated by running tests under native + sanitizers, pinning golden bytes across x86-64/ARM64, and keeping the external log authoritative.
2. **`pkg/verify` and Lean 4.35** for model and proof checking.
3. **BLAKE3 collision resistance** for table naming and integrity.
4. **Filesystem atomicity of `rename` and durability of a completed `fsync`** (with lying syncs tolerated by refusing to open or rolling back within `LogRange`, never silently serving a gap).
5. **Caller compliance** with the six duties in [INTEGRATING.md](INTEGRATING.md) (durable log before apply, deterministic non-expanding operators, periodic checkpoints).
