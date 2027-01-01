# `xf` C Interface Reference

`embed/store.blood`, `embed/loan.blood`, `embed/export.blood`, `embed/read.blood`, `embed/env.blood`, `embed/status.blood`, and `embed/operators.blood` export a C ABI, which `blood` compiles into a static library. It can change with any version. The Rust crate (`rust/`) builds directly on this interface; any other language with C FFI can call it under the same rules.

---

## 1. Handles and Concurrency

Every live object is an opaque `u64` handle: **environment**, **store**, **loan**, **reader**, **snapshot**, **scan**, or **export**. A loan has a second number, its `serial`: see [Lending work](#lending-work).

- **Cross-handle concurrency is safe.** Calls on *different* handles may run concurrently on any OS threads.
- **Same-handle concurrency is refused while a lease is held.** Two calls on the same handle do not race; if one overlaps another's box lease, the second immediately returns `XF_BUSY` (`-1`). This holds for environment handles too, although a call leases one only for the moment that it takes to make a counted share: see [Environment calls](#environment-calls) for how several threads use one environment.
- **Invalid or retired handles** return `XF_INVALID` (`-2`).
- **One `context` per store.** Every call that may invoke host operators accepts a `u64 context` pointer. Pass the same `context` for a store and all loans, readers, snapshots, and scans derived from it, and keep what it points to alive until all calls return.

---

## 2. Status Codes

Positive codes report outcomes; `0` reports a trap; negative codes report errors.

| Constant | Value | Meaning |
|---|---:|---|
| `XF_OK` | `1` | Call succeeded. |
| `XF_NONE` | `2` | Key absent (`xf_snapshot_get`, `xf_reader_get`), scan ended (`xf_scan_next`), no work to lend now, or some is lent already (`xf_lend`), or loan finished (`xf_loan_advance`). |
| `XF_TOO_SMALL` | `3` | Caller buffer too small; `*len` holds required byte count. Retry with a larger buffer. |
| `XF_TRAPPED` | `0` | Blood assertion or runtime trap fired. Call `blood_last_trap_msg()` on the same thread for details. |
| `XF_BUSY` | `-1` | Handle is in use on another thread or was lost to a trap. |
| `XF_INVALID` | `-2` | Unknown, closed, or wrong-type handle, a loan that is back already, not over yet or another store's, or malformed argument/encoding. |
| `XF_IO` | `-3` | Disk read/stat error; safe to retry. |
| `XF_CORRUPT` | `-4` | Checksum mismatch, malformed format, or missing table file. |
| `XF_CONFIG` | `-5` | `Config` failed validation, or there is no such partition to stagger it for. |
| `XF_LOCKED` .. `XF_WRONG_OPERATORS` | `-6` .. `-11` | `StoreRefused`: directory locked (`-6`), no manifest (`-7`), exists (`-8`), log trimmed (`-9`), log behind (`-10`), wrong operators (`-11`). |
| `XF_OUT_OF_ORDER` | `-12` | `lsn <= applied`. Store unchanged. |
| `XF_RECORD_TOO_LARGE` | `-13` | Record exceeded `record_bytes_max`. Store unchanged; apply empty batch at same LSN. |
| `XF_STOPPED` | `-14` | Store stopped on a disk or corruption error. Call `xf_stop_cause` for details. |
| `XF_SNAPSHOT_TOO_OLD` | `-15` | Snapshot expired or store closed. From `xf_reader_get`: the store expired the snapshot that the call held, while it read a file or read a key whose in-memory versions (base value and operands) exceeded one slice. Call again. |
| `XF_TOO_MANY` | `-16` | Handle table full. |
| `XF_WOULD_BLOCK` | `-17` | `in_memory != 0` read needed disk I/O; retry with `in_memory = 0`. |
| `XF_STORE_CLOSED` | `-18` | Parent store of `reader` or `export` closed. |
| `XF_WAITING` | `-19` | `xf_apply` needs the outstanding `loan` back or further advanced, or with `XF_APPLY_TRY` or `XF_APPLY_TRY_SEAL` any work done first: see [Applying a record](#applying-a-record). With `shared_memtables`, the loan can also have the memtable whose memory the record needs. |
| `XF_TAKEN` / `XF_TARGET_DAMAGED` / `XF_EXPORT_UNDERWAY` | `-20` .. `-22` | Export directory has non-export files (`-20`), newest export corrupt (`-21`), or another export already holds the store's root (`-22`). |
| `XF_MEMORY_FULL` | `-23` | The shared environment has too little memory. From create, open, or import: no room for the store's memtables or table metadata. From `xf_apply` with `shared_memtables`, it can be the memtables: see [Environment calls](#environment-calls). Otherwise, from `xf_apply`: the tables of all stores in the environment need too much memory, a condition global to that environment. The record is not applied, so the applied LSN and all keys and values are as before, and the store is not stopped and can still be read. But the call may have made room first: snapshots can have expired (`XF_SNAPSHOT_TOO_OLD`), the shared cache can be smaller, and a root that was waiting can have been published, which raises the durable LSN. Never skip the record; apply the same one again. The condition clears once enough tables are freed: the owning store runs cleanup (`xf_apply`, or `xf_publish` when a root waits), closes (`xf_close`), or is reclaimed (`xf_env_reclaim`); or the operator raises `metadata_bytes_max` with `xf_env_resize_metadata` or `cache_bytes_max` with `xf_env_resize_cache` sufficiently. Releasing a snapshot alone does not free its table metadata immediately; the owning store must run cleanup, close, or be reclaimed. |
| `XF_TOO_BUSY` | `-24` | Every shared slot for a scan, or for a snapshot, in the environment is in use. `xf_reader_get` needs a snapshot slot if it must read a file, or if a memtable holds more than one slice of complete entry versions for the key (more than 4,096 versions or 256 KiB across multiple versions, counting the base value and operands together; a single larger entry still fits in one slice), even with all of it in memory. Retry later. The store's writer keeps one reserved slot of each kind. |

---

## 3. Trap Containment and Directory Lock Recovery

- Blood catches traps inside every `xf_*` entry point and returns `XF_TRAPPED` (`0`) without unwinding across C.
- A trapped handle stays `XF_BUSY` and its Blood memory remains allocated until process exit.
- After a trap, the host may still call `xf_reader_release` on every reader of the store, on any thread. It takes no lock that the trapped call could hold. The reader whose call trapped returns `XF_BUSY` and stays allocated, so each trapped call loses one handle at most. Do not release snapshots or close scans of that store: they need such a lock.
- `xf_create`, `xf_open`, and `xf_import` write the directory's lock file descriptor into `*lock`. When `env` is nonzero they require a non-null `out_store_id` and write the store's id there, which `xf_env_reclaim` takes; when `env` is zero, `out_store_id` may be null or receives zero. The `store`, `lock`, and `out_store_id` outputs are written only on `XF_OK`; on any failure, including `XF_TOO_MANY`, they are left unchanged.
- If a store stops due to a trap or host panic (so `xf_close` is skipped), the host may close `*lock` **once no helper or writer thread is using the store**, allowing the same process to immediately reopen the directory and replay. With a shared environment, call `xf_env_reclaim(env, store_id)` as well, under the same condition: no thread may be in a call on the store, not even one that waits inside `xf_apply` or `xf_loan_advance`.
- With a shared environment, call `xf_env_release_oversize(env, store_id)` **at once** when `xf_apply`, `xf_publish`, `xf_lend`, `xf_loan_advance`, or `xf_take_back` returns `XF_TRAPPED`, on the thread that made the call. The store may have trapped while it worked on an entry of more than 1 MiB, and until this call other stores can wait for that memory. Other threads may still be using the store. It keeps all else that it reserved until `xf_env_reclaim`. Calling this twice, or for a store that has no such memory, does nothing. Use a handle that no other thread is using, so that this cannot return `XF_BUSY`: other stores wait until it succeeds.
- A trap during create, open, or import before a store handle is returned leaves the directory locked until the process exits. In a shared environment, what the store counted for its table metadata, and its place among the open stores, also stay taken until the environment goes, because the host has no store id to reclaim.

---

## 4. Required Host Callbacks (`embed/operators.blood`, `embed/xf_host.h`)

The host links five C symbols that Blood invokes during writes, compaction, and reads. **None may unwind into Blood.** Because `blood build --emit-header` emits only exported `xf_*` functions, include [`embed/xf_host.h`](../embed/xf_host.h) alongside the generated `xf.h` so the C compiler checks all five callback signatures at compile time.

Note on `blood_thread_enter`: the Blood-generated header declares `blood_thread_enter` for runtime internals, but C/Go/Java hosts calling `xf_*` entry points do not need to call it on foreign threads.

| Symbol | Purpose |
|---|---|
| `uint64_t xf_host_id(uint64_t context)` | Returns the operator version ID stored in the manifest. |
| `int32_t xf_host_apply(context, key, key_len, has_value, val, val_len, op, op_len, out, out_len, *len)` | Writes merged value into zeroed `out[0..out_len]` and total length into `*len`. Returns `0` on success, `-1` on panic/failure. |
| `int32_t xf_host_combine(context, key, key_len, older, older_len, newer, newer_len, out, out_len, *len)` | Combines two operands into `out`, setting `*len`. Returns `0` or `-1`. |
| `int32_t xf_host_keep(context, key, key_len, val, val_len)` | Returns `1` to keep, `0` to drop, `-1` on panic/failure. |
| `void xf_host_lend(uint64_t lent, const uint8_t *at, size_t len)` | Records a zero-copy borrow of Blood-owned bytes during `xf_snapshot_get`, `xf_reader_get` or `xf_scan_next`. |

### Zero-copy lending lifetime

When `xf_snapshot_get`, `xf_reader_get` or `xf_scan_next` returns `XF_OK`, the pointer passed to `xf_host_lend` stays valid **until the next call on that same snapshot, reader or scan handle** (including `xf_snapshot_release` / `xf_reader_release` / `xf_scan_close`), except that `xf_scan_expect` only schedules disk read-ahead and leaves any lent scan batch valid. Calling any other operation on that handle overwrites or frees the lent buffer. Do not dereference lent bytes if the call returned anything other than `XF_OK` (or if the host stopped the store concurrently).

---

## 5. Binary Record and Scan-Batch Wire Formats

- **Writes passed to `xf_apply`:** concatenated entries of `[kind: u8][key_len: u32 LE][body_len: u32 LE][key][body]` where `kind` is `0` (Put), `1` (Delete, `body_len` must be `0`), or `2` (Merge). Each entry adds 9 header bytes, matching `ENTRY_HEADER_BYTES`.
- **Pairs lent by `xf_scan_next`:** concatenated entries of `[packed_lens: u64 LE][key][value]` where `key_len = packed_lens & 0xffff_ffff` and `value_len = packed_lens >> 32`.

---

## 6. Exported Functions Summary

- **Environment:** `xf_env_new`, `xf_env_share`, `xf_env_release`, `xf_env_resize_cache`, `xf_env_resize_metadata`, `xf_env_stats`, `xf_env_reclaim`, `xf_env_release_oversize`, `xf_env_for_store`
- **Lifecycle:** `xf_defaults`, `xf_config_staggered`, `xf_read_config`, `xf_create`, `xf_open`, `xf_import`, `xf_close`
- **Writes & Helper:** `xf_apply`, `xf_publish`, `xf_progress`, `xf_stop_cause`, `xf_store_config`, `xf_store_memtable_bytes`, `xf_store_trim_free_slabs`, `xf_lend`, `xf_loan_advance`, `xf_take_back`
- **Reads:** `xf_snapshot`, `xf_snapshot_share`, `xf_reader`, `xf_reader_share`, `xf_reader_get`, `xf_reader_snapshot`, `xf_reader_release`, `xf_snapshot_get`, `xf_snapshot_release`, `xf_scan`, `xf_scan_next`, `xf_scan_expect`, `xf_scan_close`
- **Exports:** `xf_export`, `xf_export_root`, `xf_export_copy_to`, `xf_export_release`, `xf_exports_in`

### Making a configuration

Calls that take a configuration take the nine fields of `xf.Config` in order, as `uint64_t`: `memtable_bytes_max`, `cycle_records_max`, `record_bytes_max`, `table_bytes_target`, `block_bytes_target`, `level_1_bytes_max`, `level_growth`, `levels`, and `first_cycle_from`. `xf_defaults` writes the defaults. `xf_store_config(store, config, config_len)` writes the nine fields that `store` was created with, and returns `XF_INVALID` if `config_len` is not 9. `xf_read_config(path, path_len, config, config_len)` reads and verifies the manifest at `path` without locking or opening the store, writing its nine fields; it returns `XF_NO_MANIFEST` if there is no manifest, `XF_CORRUPT` if the manifest is damaged or of another format, `XF_IO` on a disk error, and `XF_INVALID` if `path` is not UTF-8 or `config_len` is not 9.

`xf_config_staggered(config, config_len, partition, partitions)` changes such an array for the store of one partition, so that stores on one disk take turns to write: see [Many stores on one disk](INTEGRATING.md#many-stores-on-one-disk). `partitions` must be at most 2<sup>32</sup>; the head start is quantized to a 16-bit offset, so more than 65,536 partitions or more than `cycle_records_max` partitions may share a starting point. Every replica must pass the same numbers. It returns `XF_CONFIG` if `partition` is not below `partitions` or if `partitions` exceeds 2<sup>32</sup>, and `XF_INVALID` if `config_len` is not 9. Either way, the array stays as it was.

### Applying a record

The last argument of `xf_apply`, `mode`, says how to apply the record:

| `mode` | The record | What the call may wait for |
|---|---|---|
| `XF_APPLY_RECORD` (0) | An ordinary one | The disk, for what is due and not lent |
| `XF_APPLY_CHECKPOINT` (1) | A checkpoint | The disk, until the tables of its root are written |
| `XF_APPLY_SEAL` (2) | The same checkpoint, with the same root | The disk, for the compaction of its cycle if that is not done. Not for the tables of its root, which the next loan makes |
| `XF_APPLY_TRY` (3) | An ordinary one | Nothing |
| `XF_APPLY_TRY_SEAL` (4) | The same checkpoint as modes 1 and 2, with the same root | Nothing |

Any other `mode` returns `XF_INVALID`. No replica needs to know which of modes 1, 2 and 4 another one uses for a checkpoint, or which of modes 0 and 3 for an ordinary record.

The call returns `XF_WAITING` if it needs a loan back, and has applied nothing. Finish the loan, call `xf_take_back`, and apply the record again. With `XF_APPLY_TRY` and `XF_APPLY_TRY_SEAL`, it returns `XF_WAITING` also when the store has work of its own to do first. Then lend that out and try again, or apply the record with mode 0, or a checkpoint with mode 1 or 2. The applied and durable LSNs and all roots are then as before the call, but snapshots can have expired if tables exceed their budgets. Call `xf_lend` between two tries: it also notices what the last loan has published, and can define the root that the record needs. A seal goes in once the last cycle's root is published and its compaction is done, which can take several loans.

### Lending work

- **`xf_lend(store, *loan, *serial)`** names a loan by two numbers, and the calls below take both. `loan` is the handle that the store keeps for all its loans. `serial` tells them apart, and is one higher for each.
- **A store reserves one handle for its loans.** The first `xf_lend` takes it, whether or not there is work, and the store keeps it until `xf_close`. So only the first call can return `XF_TOO_MANY`: make it when the store opens, and later snapshots can never leave the store without a loan. Nothing is lent after that error, and the call can be repeated once a handle is free.
- **`xf_loan_advance(loan, serial, context, bytes)`** does part of the work, and returns `XF_NONE` once the loan can go back.
- **`xf_take_back(store, loan, serial, is_over)`** takes only the loan of that store. If `is_over` is zero, the work is dropped and the store can only be closed. If not, the loan must be over: `xf_loan_advance` has returned `XF_NONE` for it.
- **A call that is late, repeated or too early changes nothing.** Both calls return `XF_INVALID` for a loan that is back already, also while the store has lent another. `xf_take_back` does so too for another store's loan, and for one that is not over unless `is_over` is zero. The loan that is out, and all stores, are then as before.
- **`xf_close`** drops what is still lent, and no other call on the store comes in between. It returns `XF_BUSY`, and leaves the store open and its loan out, while a thread is in `xf_loan_advance` on its loan, or if such a call trapped.

After a seal in mode 2 or 4, call `xf_lend`. That loan makes the tables. Once it is back, the next `xf_lend` defines the root, and that loan publishes it. The store cannot do this without the calls, so keep making them if no more records come. If nobody takes loans, use mode 1.

`xf_progress` never waits for the disk or for a loan. It deletes no files, so call it as often as needed. It returns `XF_OK` also after the disk has stopped the store, so ask `xf_stop_cause` if the durable LSN does not rise.

### Environment calls

`xf_env_new` takes the memtable budget, snapshot slab budget, cache budget, reader scan limit (`scans_max`), reader snapshot limit (`snapshots_max`), budget for large steps (`oversize_bytes_max`), budget for table metadata (`metadata_bytes_max`), and two flags that are set if not zero, `prefault` and `shared_memtables`. It writes an environment handle. `xf_env_share` makes another handle on the same environment; `xf_env_release` gives one back. `xf_env_resize_cache` changes the shared cache budget. `xf_env_stats` writes the twelve `EnvStats` fields in order (`stores_open`, `reserved_memtable_bytes`, `active_memtable_bytes`, `quiet_memtable_bytes`, `snapshot_slab_bytes`, `cache_bytes`, `cache_bytes_max`, `scans_open`, `snapshots_open`, `oversize_bytes_in_use`, `metadata_bytes`, `metadata_bytes_max`); `scans_open` is the number of shared reader scan slots in use (including writer scans that fell back to the shared pool, and excluding each store's reserved writer slot), and `snapshots_open` is the same for snapshots. `xf_env_for_store` computes the tight configuration for one store from an `xf.Config` array and the snapshot and cache budgets, writing `[memtable_bytes_max, snapshot_slab_bytes_max, cache_bytes_max, scans_max, snapshots_max, oversize_bytes_max, metadata_bytes_max]`. `xf_scan` returns `XF_TOO_BUSY` when every shared reader scan slot is in use; retry later, as a store's writer keeps its reserved scan slot. `xf_snapshot` and `xf_reader_snapshot` do the same for snapshots: a snapshot takes its slot until `xf_snapshot_release`, even after it has expired.

`oversize_bytes_max` limits what flushes and compactions of all stores use together for blocks and entries of more than 1 MiB. It must be at least 1 MiB, or `xf_env_new` returns `XF_CONFIG`, and it cannot change later. When too little is left, `xf_apply` and `xf_loan_advance` wait inside the call. Stores go on in the order in which they came.

With `shared_memtables`, stores reserve no memory for memtables, so many more fit. Together their memtables never take more than the memtable budget. `xf_apply` returns `XF_MEMORY_FULL` if the record could need more than is left. No LSN or root has changed then, and snapshots have expired only if tables needed too much as well. Apply the same record again once other stores have given memory back:

- `xf_store_trim_free_slabs(store)` gives back what a store keeps for its next memtable. That may be nothing, and it frees no memtable that still has records. It changes no contents and no root.
- A checkpoint record writes a store's memtable to tables. Without writes it needs no more memtable memory, so it goes in however full that budget is. It can still be refused with `XF_MEMORY_FULL` if the tables of all stores take too much. If the last root still waits to be published, the call publishes that first.
- `xf_store_memtable_bytes(store, *bytes)` writes what a store's memtables take, with what it keeps for the next one. The sum over all stores is `active_memtable_bytes` in the stats.

[STATIC_MEMORY.md](STATIC_MEMORY.md#23-memtables-that-stores-share) says how large the budget has to be.

`metadata_bytes_max` limits what the indexes and filters of all stores' tables take. It must be at least 1, or `xf_env_new` returns `XF_CONFIG`. `xf_env_for_store` makes it as large as it can be, because the settings do not say how much data there will be. `xf_env_resize_metadata` changes it, and takes 0 as 1. What tables need beyond this comes out of the cache, so `cache_bytes_max` in the stats is what is left for blocks. After that, a store that applies a record or publishes a root lets go of its own oldest snapshots that keep old tables, which then return `XF_SNAPSHOT_TOO_OLD`, and then `xf_apply` returns `XF_MEMORY_FULL`. That failure is global to the environment: any store's tables can refuse another store's record. It clears once enough tables are freed—when the owning store runs cleanup (`xf_apply`, or `xf_publish` when a root waits), closes, or is reclaimed—or when `xf_env_resize_metadata` or `xf_env_resize_cache` raises the budget sufficiently. Releasing a snapshot alone does not free its table metadata immediately; the owning store must run cleanup, close, or be reclaimed. [STATIC_MEMORY.md](STATIC_MEMORY.md#53-table-metadata-budget) has the details.

`xf_create`, `xf_open`, and `xf_import` take `env` first and `out_store_id` after `lock`. With `env == 0` they make a private environment and `out_store_id` may be null or receive zero; with `env != 0` it must be non-null and receives the store's id. They lease the environment box only to take a counted share, and restore it before any disk I/O. The `xf_env_*` calls lease it the same way, only to take a share before doing their work, so a long cache or metadata resize holds no box lease.

Two calls that lease one `env` handle at the same moment still collide, and the later one returns `XF_BUSY`. A host that uses one environment from several threads avoids this in one of two ways:

- Give each thread a handle of its own with `xf_env_share`.
- Keep one handle behind a mutex. For each call, hold the mutex only for `xf_env_share`, make the call on the copy, and then release the copy with `xf_env_release`. The Rust crate does this.

Either way, make two more handles at the start, each with a mutex of its own: one only for `xf_env_release_oversize`, and one only for `xf_env_reclaim`. These calls must work even when the process can have no more handles (`XF_TOO_MANY`). They also need to be apart, because `xf_env_reclaim` can wait for a resize, and other stores wait for `xf_env_release_oversize`.

`xf_create`, `xf_open` and `xf_import` need room for the store's handle, and find out only at the end. If one returns `XF_TOO_MANY`, what it made on disk stays, so another `xf_create` in that place returns `XF_EXISTS`: use `xf_open`. A pre-call probe (such as `xf_env_share`) checks for room but reserves no slot; another thread can still take the last handle before the store is boxed, leaving the directory on disk to be opened with `xf_open`.

### Snapshots and scans

`xf_snapshot_share(snapshot, out)` makes another handle on the same snapshot point and writes its number to `*out`. The new handle takes one of the shared reader snapshot slots; it never takes a writer's reserved slot. Calls on the two handles may run concurrently, and each handle keeps its own lent buffer. A null `out` returns `XF_INVALID`. On any failure, `*out` is unchanged. It returns `XF_SNAPSHOT_TOO_OLD` if the snapshot has expired or its store is closed, `XF_TOO_BUSY` if every shared snapshot slot is in use, and `XF_TOO_MANY` if the handle table is full; in the last case the new snapshot is released.

`xf_scan(snapshot, from, from_len, to, to_len, is_backward, *scan)` opens a scan over the half-open range `[from, to)`. Both bounds are byte-slice keys; an empty `to` slice (`to_len == 0`) is the lowest possible key and therefore yields an empty range rather than an unbounded scan. Hosts that need an unbounded scan pass an upper key strictly above every valid key in their keyspace.

### Readers

A reader reads the store on any thread while another thread writes. `xf_reader(store, *reader)` makes the first one.

`xf_reader_share(reader, out)` makes another reader of the same store and writes its number to `*out`. Calls on the two may run concurrently, so give each thread its own. It takes a handle but no snapshot slot. A null `out` returns `XF_INVALID`, and a full handle table returns `XF_TOO_MANY`. On any failure, `*out` is unchanged.

`xf_reader_get(reader, context, key, key_len, in_memory, lent)` lends the value of `key` after the last applied record. For one key it costs less than taking a snapshot, but two calls may see different records.

- **If memtables and cached blocks have the answer,** it takes no snapshot slot, so it works even when all are in use. The last case below is the exception.
- **If it needs a file,** it holds a snapshot slot until it returns. It can then return `XF_TOO_BUSY` when no slot is free, or `XF_SNAPSHOT_TOO_OLD` when the store expired its snapshot before the disk had answered. The caller can retry either. With `in_memory != 0` it returns `XF_WOULD_BLOCK` instead, without a slot.
- **If the key's complete entry versions in a memtable exceed one slice** (more than 4,096 versions or 256 KiB across multiple versions, counting the base value together with operands; a single larger entry still fits in one slice), it holds a slot and keeps the memtable until it returns, even if all of it is in memory and with either value of `in_memory`. So it can return `XF_TOO_BUSY` or `XF_SNAPSHOT_TOO_OLD` here, too.

It returns `XF_STORE_CLOSED` once the store is closed. The reader keeps the memory of the last value until the next value that it reads, or until its release.

---

## 7. Measured FFI Overhead

Measured with `trial/cost.sh` (all data in memory, devbox):

| Operation | Inside Blood | From Rust (copying) | From Rust (lending) | FFI overhead |
|---|---:|---:|---:|---:|
| Point `get` (table) | 655 ns | 976 ns | 674 ns | +19 ns |
| Point `get` (memtable) | 362 ns | 649 ns | 387 ns | +25 ns |
| Scan per pair (20k pairs) | 62 ns | 147 ns | 70 ns | +8 ns |
| `apply` (4 puts) | 1,617 ns | 2,240 ns | 1,771 ns | +154 ns |
