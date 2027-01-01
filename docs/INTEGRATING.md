# Integrating `xf`

`xf` is an embedded, ordered key-value store built for distributed databases and replicated systems. It puts correctness and predictability first. It writes no write-ahead log (WAL), uses no wall clock, and never runs background work that alters stored bytes.

Read this page before embedding `xf`. If your caller obeys these six duties, every replica reaches byte-identical roots and survives crashes without silent data loss.

**Core terms:**
- **LSN:** strictly increasing `u64` position of each record in your log (starting above `0`).
- **Cycle and checkpoint:** writes collect in memory until a cycle ends by byte limit, record count, or a record with `is_checkpoint = true`.
- **Root and root hash:** each finished cycle flushes immutable tables and writes a manifest naming them; its `(lsn, BLAKE3(manifest))` is the root.
- **Defined vs. published:** a root is *defined* when computed in memory, and *published* once `fsync`ed to disk (`progress().durable`).

---

## The Six Caller Duties

1. **Make each record durable in your log before calling `apply`.**
   `xf` has no WAL. If power fails after the store publishes a root but before your log persists the record, `xf` wakes up ahead of your log and `Store::open` refuses with `Error::LogBehind`.

2. **Pass records one by one, in strictly increasing LSN order.**
   LSNs start above `0` and may have gaps. Never merge multiple log records into one `apply` call; batching belongs inside a `Transaction`, which still ends and applies each record separately. Otherwise replicas that group commits differently end cycles at different records and diverge.

3. **Trim your log only up to `progress().durable`, never `progress().applied`.**
   `apply` returns before a record reaches disk. On restart, `Store::open` returns the newest durable root; replay every record with `lsn > progress().durable`. If your log trimmed past that root, `Store::open` refuses with `Error::LogTrimmed`.

4. **Replace a rejected `Error::RecordTooLarge` with an empty record at the same LSN.**
   Every replica rejects the same oversized record and leaves the store unchanged. Do not skip its LSN: record counts advance cycles, so skipping changes when cycles end. Apply `&[]` at that LSN instead (with the same `is_checkpoint` flag).

5. **Write periodic checkpoint records (`is_checkpoint = true`) into the log.**
   A quiet log never fills `memtable_bytes_max` or `cycle_records_max`, so its tail stays unpublished and cannot be trimmed. A checkpoint record ends the cycle deterministically on every replica. Never trigger local flushes on a wall clock.

6. **Keep all replicated state in the log, and keep `Operators` deterministic and non-expanding.**
   - Secondary indexes, migrations, and backfill state that must stay consistent with replicated state belong in log records. Keep node-local state (locks, metrics, local metadata) in a separate local store.
   - `Operators::apply`, `combine`, and `keep` must be deterministic (depending only on their arguments), satisfy associativity for both `apply` (`apply(apply(v, a), b) == apply(v, combine(a, b))`) and `combine` (`combine(combine(a, b), c) == combine(a, combine(b, c))`), treat filtered values as absent (`!keep(k, v) => apply(v, a) == apply(None, a)`), and never write more bytes than their inputs together (`older.len() + operand.len()`). For plain `Put`/`Delete`, pass `NoOperators`.
   - Bump `Operators::id()` whenever operator behavior changes; never deploy different operator logic under the same `id`.

---

## Startup and Recovery Recipe

Always keep two durable numbers on the log side:
- `trimmed`: the highest LSN your log has trimmed (`0` if none).
- `highest`: the highest LSN your log has ever held (`0` for a brand-new log).

`Config` is the replicated configuration shared by all replicas and recorded in the manifest; `LocalOptions` holds node-local settings (cache size, snapshot retention) that never change stored bytes.

```rust
let log = LogRange { trimmed, highest };
let mut store = match Store::open(&dir, log, options, MyOps) {
    Ok(store) => store,
    Err(Error::NoManifest) if trimmed == 0 => {
        Store::create(&dir, log, config, options, MyOps)?
    }
    Err(err) => return Err(err),
};

// Optional: move table builds, compaction, and root publishing off the writer thread.
// (`start_helper` returns `std::io::Result<()>`.)
store.start_helper().expect("helper thread");

// Replay everything after the last durable root.
let start = store.progress()?.durable;
for record in log_records_after(start) {
    match store.apply(record.lsn, &record.writes, record.is_checkpoint) {
        Ok(()) => {}
        Err(Error::RecordTooLarge) => store.apply(record.lsn, &[], record.is_checkpoint)?,
        Err(err) => return Err(err),
    }
}
```

### Without an external log

A standalone host with no separate log can still open and use `xf`:

- Pass `LogRange { trimmed: 0, highest: u64::MAX }` to `Store::open` and `Store::create`. `Store::open` checks `trimmed <= root.lsn <= highest`, so that range accepts any published root.
- Start the next LSN at `store.progress()?.applied + 1` (which equals `durable + 1` right after open).
- Call `store.apply(lsn, writes, true)` and `store.publish()` when a write must survive a crash. Because `xf` has no WAL, each durable commit flushes and `fsync`s a cycle rather than appending to a sequential log; group writes or use a separate WAL when single-commit latency matters.
- Call `Store::read_config(&dir)` before `Store::open_in` to read an existing store's `Config` without locking or opening it (for example, to size a custom `Env` with `EnvConfig::for_store`), or call `store.config()` on an open store.

### Exporting and installing snapshots under consensus

`Store::export` captures the store at its newest durable root (`progress().durable`), **not** at `progress().applied`. When bootstrapping or catching up a lagging replica from an export:

1. Transfer the exported directory and install it with `Store::import` (or `Store::import_in`), which verifies every table and the manifest against the trusted root hash.
2. Replay every log record with `lsn > exported_root.lsn`, preserving each record's original `is_checkpoint` flag so the receiver reaches the same future roots.
3. **If your consensus library tracks only a single applied index** (for example, Raft state-machine interfaces whose `SaveSnapshot` assumes the snapshot covers up to the sender's last applied index and does not resend entries after `exported_root.lsn`), bundle the post-root tail records `(exported_root.lsn, applied]` alongside the export and replay them on the receiver after `Store::import`. Never force a local checkpoint on the sender to make `durable == applied`: ending a cycle locally diverges that replica's roots from its peers.

---

## Many Stores on One Disk

A host that runs a store for each partition should create them so that they take turns to write:

```rust
// `partitions` is how many there are in all, not how many this host has.
let config = Config::default().staggered(partition, partitions)?;
let store = Store::create_in(&env, &dir, log, config, options, MyOps)?;
```

Otherwise partitions that get records at the same rate end their cycles at the same time, and all flush at once. `staggered` spreads the first cycles of the partitions across a full cycle, and leaves every later cycle whole. The stores need no more memory for it. `partitions` must be at most 2<sup>32</sup>. Internally the head start is a 16-bit offset (0–65,535 of 65,536 steps), so the spacing is best-effort at fine granularity: when `partitions` approaches the cycle's number of records or exceeds `65,536`, rounding can still land two adjacent partitions on the same record.

- **Every replica of a partition must pass the same two numbers.** The derived 16-bit offset is stored in the manifest and root, so replicas with different offsets produce different roots. Keep `partitions` with the rest of the configuration that all replicas share.
- **It matters only for `create`.** `Store::open` and `Store::import` take the configuration from the manifest. To stagger stores that exist already, make new ones from the log.
- **Spread your checkpoints too.** A checkpoint record ends a cycle, so one that goes to all partitions at the same moment puts them back in step.
- **`Error::BadConfig`** means that `partition` is not below `partitions`, or `partitions` exceeds 2<sup>32</sup>. Pass the right numbers. No store was made.

See [DESIGN.md](DESIGN.md#stores-that-take-turns) for how it works.

---

## If the Thread Must Not Wait

`Store::apply` can wait for the disk: a checkpoint for its own tables, and any record for a helper that is late. A thread that serves many stores can use these calls instead, all with a helper running:

- **`Store::try_apply(lsn, writes)`** returns `Ok(false)` instead of waiting. The record is then not applied: `applied` and all keys and values are as before. But the call also takes back what the helper has finished, as `progress` does. So `durable` and the newest root can have moved on for earlier records, and snapshots over their budget can have expired. Keep the record, serve other stores, and try the same record again after a while. With a helper that goes on, that is enough, and `apply` is never needed. `Err(Error::MemoryFull)` means that the helper cannot make room, so see the table below. Do not mirror the store's cycles from `Config` to guess when a record would wait: a store that was opened or imported has the `Config` that it was made with.
- **`Store::seal(lsn, writes)`** applies a checkpoint record, but leaves the tables of its root to the helper. It gives the same root as `apply` with `is_checkpoint = true`, so replicas need not agree on which one they call. It still waits if the helper has not finished the compaction of the cycle that ends, as when checkpoints follow each other quickly. Without a helper, `seal` is `apply` with `is_checkpoint = true`: it makes the tables itself, and you must call `publish` to make the root durable.
- **`Store::try_seal(lsn, writes)`** applies the same record as `seal`, but returns `Ok(false)` where `seal` would wait. The cycle has then not ended, and the record is not applied. Call `progress` and try again after a while, as with `try_apply`. If a lock guards the store, release it between two tries, so that readers and other writers of the store do not wait for the helper. After `Ok(true)`, keep calling `progress` until the root is durable, as after `seal`. Start a helper first. Without one, `try_seal` can decline for good. If it does return `Ok(true)`, neither `progress` nor `publish` makes that root durable, only later records do. Use `seal` and then `publish` instead.
- **`Store::progress()`** never waits. It moves `durable` on only while a helper runs. After a seal, call it now and then until `durable` has reached the seal's LSN. Without a helper, that never happens: call `publish`. It also hands the helper its next work, so a store without new records needs these calls. If the disk stops the store, `progress` still succeeds each time, but `durable` never rises again. So a caller that waits for `durable` must also ask `Store::stop_cause()`, which returns the failure. `apply`, `try_apply`, `seal`, `try_seal` and `publish` return it as `Error::Stopped`.

```rust
let is_applied = if record.is_checkpoint {
    store.try_seal(record.lsn, &record.writes)?
} else {
    store.try_apply(record.lsn, &record.writes)?
};
if !is_applied {
    // Try this record again later, and serve other stores until then.
}
let trim_up_to = store.progress()?.durable;
```

---

## Error Handling Matrix

| Error | What happened | What the caller must do |
|---|---|---|
| `Error::RecordTooLarge` | Record exceeded `Config::record_bytes_max`. Store unchanged. | Apply an empty batch (`&[]`) at the same LSN on every replica. |
| `Error::OutOfOrder` | `lsn <= applied`. Store unchanged. | Bug in caller replay logic; verify cursor starts at `progress().durable + 1`. |
| `Error::Outdated` | `Store` applied records after `Store::begin`. | Re-run transaction from a fresh `store.begin()`. |
| `Error::WouldBlock` | `get_in_memory` / `next_batch_in_memory` needs disk I/O. | Dispatch the same read on a blocking thread with `get` / `next_batch`. |
| `Error::SnapshotTooOld` | Snapshot exceeded `LocalOptions` retention caps, or the `Env` needed the memory that it kept, or store closed. | Drop snapshot/scan and retry from a fresh `reader.snapshot()`. After `Reader::get`, call it again. |
| `Error::TooBusy` | Every shared slot for a scan, or for a snapshot, in the `Env` is in use. `Reader::get` needs one if it must read a file, or if the key's complete in-memory versions (base value and operands together) exceed one slice (more than 4,096 versions or 256 KiB across multiple versions; a single larger entry still fits in one slice). | Release scans and snapshots that are no longer needed, expired ones too, then retry. For readers, retrying cannot help when `EnvConfig::scans_max` or `EnvConfig::snapshots_max` is zero. The writer has one reserved slot of each kind, and shares the others with readers. |
| `Error::MemoryFull` from `create_in`, `open_in` or `import_in` | The `Env` has no room for the store's memtables, or for the indexes and filters of its tables. | Close another store, or raise the budget: `Env::resize_metadata` for indexes and filters, a new `Env` for memtables. Then retry. |
| `Error::MemoryFull` from `apply`, with `EnvConfig::shared_memtables` | The record could need more memtable memory than the `Env` has left. The record is not applied, and other replicas may have applied it. | Never skip or replace the record. Call `trim_free_slabs` on the other stores. If that is not enough, log a checkpoint for the store with the largest `memtable_bytes`, then trim that store too, or close one. Then apply the same record again. See [Memtables that stores share](STATIC_MEMORY.md#23-memtables-that-stores-share). If `Env::stats` shows `metadata_bytes` at its limit, the next row applies. |
| `Error::MemoryFull` from `apply` | The tables of all stores in the `Env` need too much memory. This condition is global to the `Env`: tables held by any store can refuse any store's record. The record is not applied: `progress().applied` and all keys and values are as before, and reads still work. To make room, the call may have expired snapshots (`Error::SnapshotTooOld`), shrunk the shared cache, or published a root that was waiting, which raises `progress().durable`. Other replicas may have taken the record. The condition clears once enough tables are freed: the owning store runs cleanup (`apply`, or `publish` when a root waits), closes, or is reclaimed; or the operator raises `metadata_bytes_max` (`Env::resize_metadata`) or `cache_bytes_max` (`Env::resize_cache`) sufficiently. Releasing a snapshot alone does not free its table metadata immediately; the owning store must run cleanup, close, or be reclaimed. | Never skip or replace the record. Have the owning store run cleanup (`apply`, or `publish` when a root waits), close it, or reclaim it—or raise `metadata_bytes_max` or `cache_bytes_max` sufficiently—then apply the same record again. Releasing snapshots first lets cleanup free their tables. Waiting alone may not help. After `Transaction::commit`, `progress().applied` says which records are left. |
| `Error::Io` | Disk read, open, or export I/O failed. Store still healthy. | Retry the operation (scans skip nothing on error). |
| `Error::Corrupt` | Corrupt or hash-mismatched data read from a table, manifest, or export. | On an export/import, discard the bad export and retry; on a live store, rebuild from a verified `Export` (`Store::import`) or another replica. |
| `Error::WrongOperators` | Existing store's manifest records a different `Operators::id()`. | Reopen with the matching `Operators` implementation. |
| `Error::StoreClosed` | Operation attempted on a closed store handle. | Drop remaining handles (`Reader`, `Snapshot`, `Scan`) and reopen if needed. |
| `Error::Stopped(Stop::DiskFull)` | `ENOSPC` during write or publish. Reads still work. | Drop `Store`, free disk space, reopen via `Store::open`, and replay. |
| `Error::Stopped(Stop::DiskFailed(_))` | Write, rename, or `fsync` failed (including `EINTR`). Reads still work. | Never retry in place. Drop `Store`, reopen via `Store::open`, and replay. |
| `Error::Stopped(Stop::Damaged(_))` | Table missing or BLAKE3 hash mismatch. | Reopening cannot fix disk corruption. Rebuild from a verified `Export` (`Store::import`) or another replica. |
| `Error::Stopped(Stop::OperatorPanicked(_) \| Stop::Trapped(_))` | Host operator panicked or internal assertion tripped. All handles on this store return `Stopped`. | Drop `Store` (closes directory lock). Fix the bug or reopen and replay. Other stores in the same process keep running. |
| `Error::LogTrimmed` / `Error::LogBehind` | Store root does not match `LogRange`. | `LogTrimmed`: import a newer root from a peer. `LogBehind`: investigate log truncation or mismatched directory. |
| `Error::Locked` | Another `Store` or process holds the directory lock. | Wait for the other holder to drop or exit, then retry. |

Blood callers handle the same cases through `xf.disk`'s typed errors (`RecordRefused`, `StoreRefused`, `Stopped`, `ExportRefused`, `ExportUnderway`, `xf.SnapshotTooOld`, `xf.TooBusy`, `xf.Corrupt`, and `std.sys.IoError`).

---

## Build Requirement for Rust Hosts

Keep unwind enabled in release builds so a panicking `Operators` implementation stops only its own store instead of aborting the process:

```toml
[profile.release]
panic = "unwind"
```
