# `xf` Architecture

This document maps the codebase from top to bottom: the four packages, the 20 dependency layers checked by `gate/layers.tsv`, and the four runtime paths through the store. Run `gate/run.sh map` to regenerate the file-by-file symbol and dependency table.

---

## 1. Four packages

`xf` splits into four packages so non-determinism, OS I/O, and FFI stay separate:

```mermaid
flowchart TD
    B["Blood callers"]
    C["C / other callers"]
    R["rust/ — Optional Rust crate (Store, Snapshot, Scan, Transaction, Export)"]
    E["embed/ — xf.embed (C ABI handles, trap containment, host operator callbacks)"]
    D["disk/ — xf.disk (Directory lock, publish order, fsync, read-ahead, open-file cache, exports)"]
    N["engine/ — xf (Pure state machine, zero OS capabilities: no clock, RNG, threads, or I/O)"]
    B --> D
    C --> E
    R --> E
    E --> D
    D --> N
```

| Package | Layers | Allowed capabilities | Responsibility |
|---|---:|---|---|
| [`engine/`](../engine/README.md) (`xf`) | 0–11 | `caps: []` (only `TableFiles` and `Operators` services) | Byte formats, LZ4, Bloom filters, memtable, cycle pacing, compaction planning, snapshots, block cache |
| [`disk/`](../disk/README.md) (`xf.disk`) | 11–17 | `caps: [.Fs]`, `ffi`: `fsync` (`SyncCall`), `xf_read_ahead` (`AheadCall`) | Directory locking, crash-safe publish order, Rule 2 failure poisoning, recovery, open-file pool, scan read-ahead, live exports |
| [`embed/`](../embed/README.md) (`xf.embed`) | 18–20 | `caps: [.Fs]`, `ffi`: `xf_*` (`extern service Host`) | Boxed `u64` handles, `XF_BUSY` single-use guards, trap catching, zero-copy read lending |
| [`rust/`](../rust/README.md) (`xf` crate) | — | Rust std + FFI | Borrow-checked reads lent from Blood's memory, `Transaction` buffering, background `Helper` thread, panic containment |

Because `engine/` declares `caps: []`, the Blood compiler rejects any direct clock read, random source, or filesystem call inside `engine/` (layers 0–11). Code in `engine/` reaches external state only through `TableFiles` and `Operators`.

---

## 2. The 21 dependency layers (`gate/layers.tsv`)

[`gate/layers.tsv`](../gate/layers.tsv) assigns each non-test file in `engine/`, `disk/`, and `embed/` an integer layer from `0` to `20`. A file may only use definitions from lower layers (`engine/loan.blood` and `disk/read_ahead.blood` share layer 11 because neither uses the other). `gate/run.sh quick` reads the compiler's call graph (`blood show --callers`) and fails on any upward or circular edge.

This lets a reader understand any file by reading only files below it.

### Band A — Bytes, Limits, and Encoding (`engine/`, layers 0–3)

Pure data structures with no state-machine logic and no I/O services.

| Layer | File | Offers |
|---:|---|---|
| 0 | `engine/bytes.blood` | `ContentId` (BLAKE3), `Corrupt`, `ByteReader`, key ordering, varints |
| 0 | `engine/config.blood` | `Config`, `LocalOptions`, `Lsn`, `Progress` (`<= 65,536`), work-budget math |
| 0 | `engine/filter.blood` | Split-block Bloom filter (`filter_hash`, `filter_add`, `filter_may_have`) |
| 0 | `engine/metadata.blood` | `MetadataBudget`: how table indexes and the block cache share memory |
| 0 | `engine/read_mostly.blood` | `ReadMostly`: a lock that many threads can read under at once. A change takes one mutex, or, if the value was lent to the readers' seats, also that of each of the eight seats, to take it back first |
| 1 | `engine/compress.blood` | Deterministic LZ4 `Compressor` and strict `decompress` |
| 1 | `engine/entry.blood` | `Entry`, `EntryKind`, `Operators` service, merge/filter laws (`operators_obey`) |
| 1 | `engine/slabs.blood` | `SlabPool` and `SlabBytes`: reused 1 MiB slabs for memtables, and how many those of a store can need |
| 2 | `engine/block.blood` | Prefix-compressed 16 KiB `Block`, `BlockBuilder`, `BlockPosition` |
| 2 | `engine/env_book.blood` | `EnvBook` and `StoreId`: what each store in an `Env` has, as numbers only |
| 2 | `engine/env_config.blood` | `EnvConfig`, `EnvStats`, and the errors `MemoryFull`, `TooBusy` and `StoreClosed` |
| 2 | `engine/entry_list.blood` | Sorted entry buffer with version folding (`combine_versions`) |
| 3 | `engine/cache.blood` | Fixed-budget S3-FIFO `BlockCache` |
| 3 | `engine/env_slots.blood` | `EnvSlots`: the scans and snapshots that stores have, counted without a lock |
| 3 | `engine/memtable.blood` | `Memtable`: one cycle's writes, sorted by a B+ tree in slabs |
| 3 | `engine/record.blood` | `Batch` and `Record`: the writes of one log record |
| 3 | `engine/table.blood` | `Table` (tail index + filter), `TableBuilder`, `TableInfo`, `BlockPlace` |

### Band B — Roots, Shared Read State, and Runs (`engine/`, layers 4–7)

Files that connect immutable tables to manifests, snapshots, and the `TableFiles` service.

| Layer | File | Offers |
|---:|---|---|
| 4 | `engine/memtable_read.blood` | Reads of a `Memtable`: one key, scans in chunks both ways, and the slices of a flush |
| 4 | `engine/manifest.blood` | `Manifest` encoding/decoding, `Root`, `TableSet`, level validation and growth |
| 4 | `engine/table_files.blood` | `TableFiles` service, the `MemoryOnly` layer, `table_open`, `table_file`, `block_place_read` |
| 4 | `engine/held_tables.blood` | `HeldTables`: the tables a store holds, each counted, and `TableShare`, with which a reader goes through one without a lock |
| 4 | `engine/cache_shards.blood` | The block cache that stores share: up to 64 `BlockCache`s, each with its own lock |
| 5 | `engine/env.blood` | `Env`: the memory that several stores share, what each reserves, and `reclaim` after a trap |
| 5 | `engine/read_state.blood` | `ReadState`: what reads need from one store (memtables, tables, snapshot pins) |
| 6 | `engine/read_handle.blood` | `ReadHandle`: the way to a `ReadState` and to `Env`, which never holds the locks of both |
| 7 | `engine/write_handle.blood` | What the writer takes from `Env` and gives back: slabs, and word of what snapshots and tables keep |
| 7 | `engine/lookup.blood` | `Lookup`: what a store holds for one key, a slice of its operands under each lock |
| 7 | `engine/root_hold.blood` | `RootHold`: linear pin that keeps a published root's tables alive during export |
| 7 | `engine/run_reader.blood` | `RunReader`: forward and backward streaming iterator across a sorted run of tables |
| 7 | `engine/table_runs.blood` | How a `ReadState` holds sets of tables, whose levels they share |

### Band C — Planning, Compaction, Store, and Loans (`engine/`, layers 8–11)

The deterministic state machine that turns log records into roots.

| Layer | File | Offers |
|---:|---|---|
| 8 | `engine/plan.blood` | `plan`, `FlushShares`, `level_bytes_goal`: mirrors `proof/budget.lean` |
| 8 | `engine/scan.blood` | `Scan`: streaming reads of a snapshot across memtables and sorted runs |
| 9 | `engine/snapshot.blood` | `Reader`, `Snapshot`: concurrent reads outside the write path |
| 9 | `engine/job.blood` | `Flush` (memtable → flush table) and `Job` (odd/even half compaction) |
| 10 | `engine/store.blood` | `Store`: `apply`, cycle boundaries, pacing, root definition, table retention |
| 11 | `engine/loan.blood` | `Loan`: lends an active `Flush` or `Job` off the apply thread without changing any root |
| 11 | `engine/store_roots.blood` | `Store`'s defined and published roots: `unpublished`, `mark_published`, `hold_published`, and the tables that they need |
| 11 | `engine/open.blood` | `Store.create`, `Store.open` and their `_in` forms: how a store gets its room, tables and first work |

### Band D — Durability, Recovery, and Exports (`disk/`, layers 11–16)

Translates engine roots into crash-safe files under the 17 rules in [FAULTS.md](FAULTS.md) (1–10 for stores, 11–17 for exports and imports).

| Layer | File | Offers |
|---:|---|---|
| 11 | `disk/read_ahead.blood` | `ReadAhead` and `AheadOfReads`: ask the OS to start reading upcoming scan blocks (hint only) |
| 12 | `disk/sync_once.blood` | `SyncCall` FFI to `fsync` without `EINTR` retry; `SyncOnce` and `RealFiles` layers |
| 12 | `disk/table_names.blood` | Package-private table filename formatting and parsing (`<64 hex>.table`) |
| 13 | `disk/open_files.blood` | Bounded pool (`OpenFiles`) of open read-only table file descriptors, and the `TablesToRead`, `OpenTables` and `TablesAhead` layers |
| 13 | `disk/table_file.blood` | The file under `new` while a table is built, table and manifest names, and which files a directory holds |
| 14 | `disk/directory.blood` | `Directory`, linear `DiskPermit` (Rule 2), manifest and reserve writes, directory locking |
| 14 | `disk/read_views.blood` | `Reader`, `Snapshot` and `Scan` with the files of their tables |
| 15 | `disk/turn.blood` | `SharedDirectory`, `DiskLock`, `DiskTurn`, `take_turn`, `try_turn`, `publish_root`, `SharedTables` |
| 16 | `disk/store.blood` | `xf.disk.Store`: `id`, `apply`, `publish`, `notice_published`, `stop`, `get`, `snapshot`, `reader` |
| 17 | `disk/open.blood` | `Store.create`, `Store.create_in`, `Store.open`, `Store.open_in`, `Store.read_config` |
| 17 | `disk/export.blood` | `Export`, `Store.export`, `Store.import`, `Store.import_in`, `exports_in`: incremental verified root copies |
| 17 | `disk/loan.blood` | `xf.disk.Loan`: runs lent engine work and publishes roots under `DiskTurn` |

### Band E — C ABI and Rust binding (`embed/` layers 18–20, `rust/`)

| Layer | File | Offers |
|---:|---|---|
| 18 | `embed/operators.blood` | `HostOperators` bridging `xf.Operators` to `xf_host_id`/`apply`/`combine`/`keep` |
| 18 | `embed/status.blood` | The `XF_*` status and stop-cause constants and formatting of the C ABI |
| 19 | `embed/store.blood` | Store `c_*` C ABI functions, boxed handles |
| 20 | `embed/loan.blood` | Loan `c_*` C ABI functions; each store takes back only its own loan |
| 20 | `embed/export.blood` | Export `c_*` C ABI functions |
| 20 | `embed/read.blood` | Reader, snapshot and scan `c_*` C ABI functions, `xf_host_lend` zero-copy buffers |
| 20 | `embed/env.blood` | Environment and lifecycle C ABI functions: `xf_env_*`, `xf_create`, `xf_open`, `xf_import` |
| Rust | `rust/src/*.rs` | `lib.rs` (`Store`, `Snapshot`), `reader.rs`, `env.rs`, `scan.rs`, `transaction.rs`, `helper.rs`, `export.rs`, `operators.rs`, `error.rs`, `ffi.rs` |

---

## 3. Four Runtime Paths

### Write and publish path

1. A Blood caller calls `disk/store.blood::Store.apply` (foreign callers enter through `embed/store.blood::c_apply`, which `rust/src/ffi.rs` wraps).
2. `disk/store.blood` runs `engine/store.blood::Store.apply_record` under `SharedTables` (so table writes go through `DiskTurn`).
3. Inside `engine/store.blood`, writes enter the active `Memtable` via `read_handle_write` in `engine/write_handle.blood`, which first takes the slabs that it lacks from `Env`. With `EnvConfig.shared_memtables`, `read_handle_reserve` takes those for the whole record before that, or refuses it. When bytes reach `memtable_bytes_max`, records reach `cycle_records_max`, or `is_checkpoint` is true, the cycle ends and freezes the memtable.
4. During the next cycle, `Flush` builds the flush table in `[0, 1/16)` of progress, defining the new `Root`. Then `Job` runs odd-half compaction in `[1/16, 1/2)` and even-half compaction in `[1/2, 1]`.
5. `disk/table_file.blood::unfinished_finish` syncs each table once before closing and renaming it. `disk/turn.blood::publish_root` syncs the directory names, writes and syncs `manifest.new`, renames it over `manifest`, then syncs the directory again (Rule 1). Only then does `Store.notice_published` advance `lsn_durable` and begin deleting leftover tables.

### Background helper path (`Loan`)

With a helper, `Store.try_apply_record` (`engine/loan.blood`) applies a record only if nothing has to be done first, and a record with `is_sealing` leaves its checkpoint's tables to the next loan. See [DESIGN.md](DESIGN.md#records-that-do-not-wait).

1. A helper thread (in Blood, or via `rust/src/helper.rs`) takes a `Loan` from `Store.lend` (`disk/loan.blood` → `engine/loan.blood`).
2. `Loan.advance` builds tables and compacts in slices while the apply thread continues writing to the active memtable. Once a root is defined, the helper publishes it under `DiskTurn`.
3. Every file mutation by either thread requires a linear `DiskPermit` lent only inside `take_turn` or `try_turn` under `DiskTurn` (`disk/turn.blood`; `gate/rules.blood` forbids creating permits outside `disk/directory.blood` and `disk/turn.blood`). A fatal I/O error poisons `TurnState.failure` so neither thread mutates files again (Rule 2).
4. `Store.take_back` installs finished outputs only at the deterministic cycle boundary (`PROGRESS_FLUSH`, `PROGRESS_HALF`, or cycle end), so root hashes match a single-threaded store byte-for-byte.

### Read path

1. Any thread takes a `Snapshot` from a `Reader` (`engine/snapshot.blood`), pinning a `ReadPoint` in `ReadState`.
2. `Snapshot.get` locks `ReadState`, together with other readers (`engine/read_mostly.blood`), only long enough to inspect memtables, Bloom filters, and block indexes, returning a `Lookup`. Block reads (`block_place_read` via `OpenFiles` and `BlockCache`) and user `Operators` run **outside** the `ReadState` lock. A key with more operands than one slice (256 KiB or 4,096 versions) takes the lock again for each further slice, and so does a scan that comes to one.
3. `Reader.get` skips the pin. It takes the same `Lookup` of the newest state under one lock, then uses only blocks that are in the cache. It takes a snapshot, and starts again, only if a block is missing or the key's complete entry versions in a memtable exceed one slice (more than 4,096 versions or 256 KiB across multiple versions, counting base value and operands; a single larger entry still fits in one slice).
4. For foreign callers, `embed/read.blood` writes the resolved value (or a packed batch of `(key, value)` pairs for `Scan`) into a buffer owned by the handle and calls `xf_host_lend(ptr, len)`. The Rust binding ties that slice's lifetime to `&mut self` on `Snapshot` or `Scan`, avoiding copies and allocations. `Reader::get` copies the value once, because its handle goes back to a pool.

### Live export and import path

1. `Store.export` (`disk/export.blood`) acquires a `RootHold` (`engine/root_hold.blood`) on the currently published root and returns at once; only one export may hold a store at a time.
2. `Export.copy_to` runs on another thread, copying only tables absent from the newest export in the target directory, verifying hashes, syncing tables, and writing and syncing the manifest last.
3. `Store.import` verifies every byte against the caller's trusted `Root` hash before opening the new store directory.

---

## 4. Where to Start Reading

| If you want to… | Start here |
|---|---|
| Read the overview, trade-offs, and benchmarks | [PAPER.md](PAPER.md) and [DESIGN.md](DESIGN.md) |
| Embed `xf` from Blood | [BLOOD_TUTORIAL.md](BLOOD_TUTORIAL.md) and [INTEGRATING.md](INTEGRATING.md) |
| Embed `xf` from Rust | [TUTORIAL.md](TUTORIAL.md) and [INTEGRATING.md](INTEGRATING.md) |
| Call `xf` from C or another language | [C_API.md](C_API.md), [`embed/store.blood`](../embed/store.blood) and [`embed/read.blood`](../embed/read.blood) |
| Audit crash safety and `fsync` rules | [FAULTS.md](FAULTS.md), [`disk/directory.blood`](../disk/directory.blood), [`disk/turn.blood`](../disk/turn.blood), [`disk/sync_once.blood`](../disk/sync_once.blood) |
| Check the compaction backlog proof | [`engine/plan.blood`](../engine/plan.blood) and [`proof/budget.lean`](../proof/budget.lean) |
| Change a file or table format | [`engine/table.blood`](../engine/table.blood), [`engine/manifest.blood`](../engine/manifest.blood), and [TOOLCHAIN.md#golden-stores](TOOLCHAIN.md#golden-stores) |
| Add a new file or check module layers | [`gate/layers.tsv`](../gate/layers.tsv) and [`gate/README.md`](../gate/README.md) |
