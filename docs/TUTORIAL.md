# `xf` Tutorial in Rust

This five-step guide walks through embedding `xf` from Rust, from crash recovery to zero-copy scans, merge operators, background helpers, and verified live exports. (For Blood callers, see the [Blood Tutorial](BLOOD_TUTORIAL.md).)

`xf` is built for distributed databases and replicated systems, where correctness and predictability come first.

## Five terms used throughout

- **LSN (Log Sequence Number):** the strictly increasing `u64` position of each record in your log (starting above `0`). `xf` has no write-ahead log of its own.
- **Cycle and checkpoint:** writes collect in an in-memory table until a **cycle** ends when it hits `memtable_bytes_max`, `cycle_records_max`, or a checkpoint record (`is_checkpoint = true`).
- **Root and root hash:** each finished cycle flushes into immutable sorted tables and produces a short **manifest** listing their content hashes and LSN. A **root** is `(lsn, id)`, where `id` is the manifest's BLAKE3 hash (the **root hash**). Replicas applying the same log reach identical root hashes; local caches, threads, and readers never change them.
- **Defined vs. published:** a root is **defined** once computed in memory, and **published** once its tables and manifest are `fsync`ed to disk (`progress().durable`). Trim your log only up to `progress().durable`.
- **Operators:** custom merge and compaction-filter callbacks (Step 3). Every manifest records `Operators::id()` so a store cannot reopen with mismatched logic. For plain `Put`/`Delete`, pass the built-in `NoOperators`.

---

## Step 1: Records, LSNs, and Crash Recovery

`apply` puts a record into memory and returns before it reaches disk. `publish` makes the newest defined root durable.

When creating or opening a store, you pass `LogRange { trimmed, highest }`: the highest LSN your log has trimmed and the highest LSN it has ever held. `Store::open` checks the durable manifest against that range and fails loudly (`Error::LogTrimmed` or `Error::LogBehind`) instead of silently opening mismatched state. `Config` is the replicated configuration shared across all replicas and saved in the manifest; `LocalOptions` holds node-local settings (cache size, snapshot retention) that never change stored bytes.

```rust
use std::path::Path;
use xf::{Config, Error, LocalOptions, LogRange, NoOperators, Store, Write};

fn step_one(dir: &Path) -> Result<(), Error> {
    let config = Config::default();
    let options = LocalOptions::default();

    // 1. Create a store under an empty log.
    {
        let mut store = Store::create(dir, LogRange::default(), config, options, NoOperators)?;
        // Record 1: ordinary write (buffered in memory, not durable yet).
        store.apply(1, &[Write::Put { key: b"k1", value: b"v1" }], false)?;
        // Record 2: checkpoint (`true`) ends the cycle so root 2 can be published.
        store.apply(2, &[Write::Put { key: b"k2", value: b"v2" }], true)?;
        store.publish()?;
        assert_eq!(store.progress()?.durable, 2);

        // Record 3: applied in memory, then we "crash" (drop without checkpoint/publish).
        store.apply(3, &[Write::Put { key: b"k3", value: b"v3" }], false)?;
    }

    // 2. Reopen and replay everything after `progress().durable`.
    let log = LogRange { trimmed: 0, highest: 3 };
    let mut store = Store::open(dir, log, options, NoOperators)?;
    assert_eq!(store.progress()?.durable, 2);
    assert_eq!(store.snapshot()?.get(b"k3")?, None);

    // Replay LSN 3 from your log.
    store.apply(3, &[Write::Put { key: b"k3", value: b"v3" }], false)?;
    assert_eq!(store.snapshot()?.get(b"k3")?, Some(&b"v3"[..]));
    Ok(())
}
```

`progress().durable` is the only safe point to trim your log. Anything applied after it comes back via replay.

---

## Step 2: Zero-Copy Snapshots, Scans, and Concurrent Readers

One thread writes through `&mut Store`. Any number of threads read through a cloned `Reader`, which creates immutable `Snapshot` handles pinned to the latest applied LSN. For a single key, `reader.get(key)` costs less: it returns a copy of the newest value, and takes no snapshot slot when the key's complete in-memory versions (base value and operands) fit in one slice (up to 4,096 versions or 256 KiB, or a single larger entry) and cached blocks. Use a `Snapshot` when several reads must see the same state.

Reads lend memory owned by the store instead of copying it into a `Vec<u8>`. Rust enforces the borrow lifetime at compile time: you cannot call `get` a second time on the same `Snapshot` while still holding the first `&[u8]`.

```rust
use std::thread;
use xf::{Error, Store, Write};

fn step_two(store: &mut Store) -> Result<(), Error> {
    store.apply(
        1,
        &[
            Write::Put { key: b"user:1", value: b"ada" },
            Write::Put { key: b"user:2", value: b"grace" },
            Write::Put { key: b"user:3", value: b"linus" },
        ],
        false,
    )?;

    // Pin the state after record 1 and hand it to another thread. A `Reader` can move there, too,
    // and take newer snapshots.
    let reader = store.reader()?;
    let mut snap = reader.snapshot()?;
    let handle = thread::spawn(move || -> Result<(), Error> {
        assert_eq!(snap.lsn(), 1);

        // Zero-copy point read: copy only if the bytes must outlive the next call.
        let name: Vec<u8> = snap.get(b"user:2")?.expect("present").to_vec();
        assert_eq!(name, b"grace");

        // Forward scan in `[from, to)`.
        let mut scan = snap.scan(b"user:", b"user;")?;
        let mut keys = Vec::new();
        while let Some((k, _v)) = scan.next()? {
            keys.push(k.to_vec());
        }
        assert_eq!(keys, vec![b"user:1".to_vec(), b"user:2".to_vec(), b"user:3".to_vec()]);

        // Backward scan / last key in range.
        assert_eq!(
            snap.last(b"user:", b"user;")?,
            Some((b"user:3".to_vec(), b"linus".to_vec()))
        );

        // Non-blocking read for async executors: fails with `WouldBlock` instead of doing disk I/O.
        match snap.get_in_memory(b"user:1") {
            Ok(val) => assert_eq!(val, Some(&b"ada"[..])),
            Err(Error::WouldBlock) => {
                // Dispatch `snap.get(b"user:1")` on a blocking thread pool.
            }
            Err(err) => return Err(err),
        }
        Ok(())
    });

    // Writes proceed concurrently; the spawned thread's snapshot still sees LSN 1.
    store.apply(2, &[Write::Delete { key: b"user:2" }], false)?;
    handle.join().expect("reader thread")?;
    Ok(())
}
```

`Snapshot::get` and `Scan::next` cost zero Rust heap allocations per point read or scanned pair (`Snapshot::last` returns owned bytes), and `get_in_memory` / `next_batch_in_memory` keep async runtimes free of blocking disk reads.

---

## Step 3: Merge Operators, Compaction Filters, and Transactions

Three features work together when your state machine updates values incrementally:

- **Merge operators (`apply` / `combine`):** apply deltas, such as counter increments, without read-modify-write.
- **Compaction filters (`keep`):** hide dead values immediately on reads and drop them lazily at the bottom level.
- **Transactions (`store.begin()`):** buffer one or more log records over a snapshot so later records can read earlier uncommitted writes, with savepoints for rollback. Each record still commits separately so replicas end cycles identically.

Because `xf` chooses when to fold operands, `apply`, `combine`, and `keep` must be deterministic, associative, treat filtered values as absent, and never write more bytes than their inputs together (`older.len() + operand.len()`).

```rust
use xf::{Error, Operators, Output, Store};

/// 8-byte wrapping counter; zero values disappear.
struct Counter;

fn u64_of(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes.try_into().expect("8-byte counter"))
}

impl Operators for Counter {
    fn id(&self) -> u64 { 1 }

    fn apply(&self, _key: &[u8], value: Option<&[u8]>, operand: &[u8], out: &mut Output<'_>) {
        let sum = value.map_or(0, u64_of).wrapping_add(u64_of(operand));
        // Result is 8 bytes <= older.len() + operand.len() (obeys the length law).
        out.extend_from_slice(&sum.to_le_bytes());
    }

    fn combine(&self, key: &[u8], older: &[u8], newer: &[u8], out: &mut Output<'_>) {
        self.apply(key, Some(older), newer, out);
    }

    fn keep(&self, _key: &[u8], value: &[u8]) -> bool {
        u64_of(value) != 0
    }
}

fn step_three(store: &mut Store) -> Result<(), Error> {
    let mut tx = store.begin()?;

    // Record 1: increment "hits" by 2, then try and roll back a speculative write.
    tx.merge(b"hits", &2u64.to_le_bytes());
    let sp = tx.save_point();
    tx.merge(b"hits", &100u64.to_le_bytes());
    tx.roll_back_to(sp);
    tx.end_record(1, false)?;

    // Record 2 reads record 1's uncommitted write, then adds 3.
    assert_eq!(tx.get_ref(b"hits")?.map(u64_of), Some(2));
    tx.merge(b"hits", &3u64.to_le_bytes());
    tx.end_record(2, true)?;

    // Commit applies records 1 and 2 separately so every replica defines the same roots.
    tx.commit(store)?;
    assert_eq!(store.snapshot()?.get(b"hits")?.map(u64_of), Some(5));
    Ok(())
}
```

Operators write straight into `Output<'_>` (store memory) and must never outgrow their inputs together; otherwise a few small merges could blow past `xf`'s compaction work bound. Never collapse multiple log records into one `end_record`.

---

## Step 4: Background Helper Thread and Fault Handling

Calling `store.start_helper()` (which returns `std::io::Result<()>`) moves flushing, compaction, and root publishing onto a dedicated thread. `apply` keeps working in memory, paces incoming records smoothly if the helper falls behind, and publishes the last root automatically even if the log goes quiet after a checkpoint.

When a disk fails or fills up, `xf` stops taking writes (`Error::Stopped`) rather than retrying an `fsync` whose fate is unknown.

```rust
use std::path::Path;
use xf::{Error, LocalOptions, LogRange, Operators, Stop, Store, Write};

fn apply_safely<O: Operators + Clone>(
    dir: &Path,
    store: &mut Option<Store>,
    lsn: u64,
    writes: &[Write],
    is_checkpoint: bool,
    log: LogRange,
    options: LocalOptions,
    ops: O,
) -> Result<(), Error> {
    let s = store.as_mut().expect("open store");
    match s.apply(lsn, writes, is_checkpoint) {
        Ok(()) => Ok(()),
        // Deterministic refusal: every replica applies an empty batch at the same LSN so cycle
        // record counts stay identical.
        Err(Error::RecordTooLarge) => s.apply(lsn, &[], is_checkpoint),
        // Local machine failure: drop, reopen, and replay from `progress().durable`.
        Err(Error::Stopped(Stop::DiskFull | Stop::DiskFailed(_))) => {
            *store = None; // Releases the directory lock.
            let mut reopened = Store::open(dir, log, options, ops)?;
            reopened.start_helper().expect("helper thread");
            *store = Some(reopened);
            // Caller now replays records from `reopened.progress()?.durable + 1..=lsn`.
            Ok(())
        }
        Err(err) => Err(err),
    }
}
```

Never skip a record on `Stopped`, and never skip an LSN on `RecordTooLarge`. Record counts advance cycles, so skipping an LSN shifts cycle boundaries across replicas.

---

## Step 5: Live Exports, Imports, and Byte-Identical Replicas

Because tables are immutable and named by BLAKE3 hash, moving a shard or bootstrapping a follower needs no write pause:

1. `store.export()` pins the published root in memory and returns immediately.
2. `export.copy_to(&export_dir)` runs on another thread while `store` keeps taking writes, copying only tables the newest export in `export_dir` lacks.
3. A second node calls `Store::import(&export_dir, root, &new_dir, ...)`, verifying every byte against the trusted `Root` hash, and replays the remaining log records.

```rust
use std::path::Path;
use std::thread;
use xf::{Error, LocalOptions, LogRange, Operators, Store, Write};

fn step_five<O: Operators>(
    primary: &mut Store,
    exports_dir: &Path,
    replica_dir: &Path,
    options: LocalOptions,
    ops: O,
) -> Result<(), Error> {
    // Assumes `primary` has already published a root at LSN 100.
    // Pin the published root and export on a background thread while writes continue.
    let mut export = primary.export()?;
    let exported_root = export.root();

    thread::scope(|s| -> Result<(), Error> {
        let exporter = s.spawn(|| export.copy_to(exports_dir));
        // Primary keeps applying records 101..=110 during the copy.
        for lsn in 101..=110 {
            primary.apply(lsn, &[Write::Put { key: b"k", value: &lsn.to_le_bytes() }], lsn == 110)?;
        }
        primary.publish()?;
        exporter.join().expect("export thread")?;
        Ok(())
    })?;

    // Drop `export` so `primary` can reclaim tables from `exported_root` once unused.
    drop(export);

    // Bootstrap replica from the verified export, then replay 101..=110.
    let log = LogRange { trimmed: exported_root.lsn, highest: 110 };
    let mut replica = Store::import(exports_dir, exported_root, replica_dir, log, options, ops)?;
    for lsn in (replica.progress()?.durable + 1)..=110 {
        replica.apply(lsn, &[Write::Put { key: b"k", value: &lsn.to_le_bytes() }], lsn == 110)?;
    }
    replica.publish()?;

    // Both replicas hold byte-identical tables and equal root hashes.
    assert_eq!(primary.progress()?.root, replica.progress()?.root);
    Ok(())
}
```

**Next:** Read [INTEGRATING.md](INTEGRATING.md) for the complete caller checklist, or [PAPER.md](PAPER.md) for the compaction proof, storage format, and RocksDB comparison.
