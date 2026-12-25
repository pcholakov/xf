# `xf` Tutorial in Blood

`xf` is written in [Blood](https://github.com/anomalyco/blood) (`0.0.22`) for **distributed databases and replicated systems**, putting **correctness and predictability above all else**.

This five-step guide shows how to embed `xf` directly from Blood—from a pure in-memory state machine to a crash-safe disk store with merge operators, helper loans, and verified live exports. (For Rust callers, see the [Rust Tutorial](TUTORIAL.md).)

Notice two Blood rules throughout every step:
1. **Your log decides what is stored.** Local choices—helper threads, caches, readers—never change a root hash.
2. **Capabilities and lifetimes are explicit.** Effects flow through `needs` / `provide`, and `linear` handles (`Store`, `Snapshot`, `Scan`, `Loan`, `Export`) cannot be forgotten or leaked.

**To run the steps,** put them in the `main.blood` of a new project, after `namespace demo`. Use the
version of Blood that [`workspace.blood`](../workspace.blood) names: [Try it](../README.md#try-it)
says how to install it. `COMMIT` is the full id of a commit of `xf`:

```sh
blood new demo && cd demo
blood pkg add github:pcholakov/xf@COMMIT --name xf --path engine
blood pkg add github:pcholakov/xf@COMMIT --name xf.disk --path disk --caps Fs --allow-ffi
```

---

## Step 1: Pure Engine Without a Disk (`xf`)

`engine/` (`namespace xf`) declares `caps: []`. It touches no clock, no randomness, and no OS filesystem. You can run the real store in memory by providing an `xf.Operators` layer and a `TableFiles` layer:

```blood
/// Minimal operators: overwrite on merge, keep every value.
pub layer Plain: xf.Operators {
    fn id() -> u64 { 0 }
    fn apply(_key: [u8], _value: Option<[u8]>, operand: [u8]) -> Vec<u8> { operand.to_vec() }
    fn combine(_key: [u8], _older: [u8], newer: [u8]) -> Vec<u8> { newer.to_vec() }
    fn keep(_key: [u8], _value: [u8]) -> bool { true }
}

/// Apply two records in pure memory and read back a value and root hash.
pub fn step_one()
    needs { xf.TableFiles }
    fails { xf.ConfigError, xf.ApplyError, std.sys.IoError, xf.Corrupt }
{
    provide { Plain } {
        let s = xf.Store.create(xf.Config.small_partition(), xf.LocalOptions.small_partition())?
        // `xf.Store` is `linear`: forgetting to close it is a compile error.
        defer xf.Store.close(move s)

        let k1 = std.bytes.of_str("k1")
        let v1 = std.bytes.of_str("v1")
        let b1 = xf.Batch { writes: [.Put { key: k1.clone(), value: v1 }], is_checkpoint: false }
        s.apply(xf.Lsn { raw: 1 }, b1)?

        // A checkpoint record ends the cycle and defines a root immediately.
        let b2 = xf.Batch {
            writes: [.Put { key: std.bytes.of_str("k2"), value: std.bytes.of_str("v2") }],
            is_checkpoint: true,
        }
        s.apply(xf.Lsn { raw: 2 }, b2)?

        assert s.root_defined().lsn == xf.Lsn { raw: 2 }
        assert s.get(k1)? == .Some(std.bytes.of_str("v1"))
    }
}
```

**Takeaway:** Because `xf.Store` is `linear`, `defer xf.Store.close(move s)` guarantees cleanup on every return and error path. Any replica applying the same records produces the exact same `s.root_defined().id`.

---

## Step 2: Real Disk, LSNs, and Crash Recovery (`xf.disk`)

`xf.disk.Store` persists tables and manifests under the ten durability rules in [FAULTS.md](FAULTS.md). Provide `xf.disk.RealFiles` (which wraps `std.sys.SystemFs` with `SyncOnce` so `fsync` never retries `EINTR`) and `xf.disk.DiskLock.Real`:

```blood
pub fn step_two(dir: str)
    needs { xf.disk.DiskLock, std.sys.Fs, xf.Operators }
    fails { std.sys.IoError, xf.disk.StoreRefused, xf.ConfigError, xf.disk.RecordRefused, xf.disk.Stopped, xf.Corrupt }
{
    let zero = xf.Lsn { raw: 0 }
    let empty_log = xf.disk.LogRange { trimmed: zero, highest: zero }
    let options = xf.LocalOptions.small_partition()

    // 1. Create a store, publish a checkpoint at LSN 2, and apply LSN 3 only in memory.
    {
        let s = xf.disk.Store.create(dir, empty_log, xf.Config.small_partition(), options)?
        defer xf.disk.Store.close(move s)

        let w1 = xf.Batch {
            writes: [.Put { key: std.bytes.of_str("k1"), value: std.bytes.of_str("v1") }],
            is_checkpoint: false,
        }
        s.apply(xf.Lsn { raw: 1 }, w1)?

        let w2 = xf.Batch {
            writes: [.Put { key: std.bytes.of_str("k2"), value: std.bytes.of_str("v2") }],
            is_checkpoint: true,
        }
        s.apply(xf.Lsn { raw: 2 }, w2)?
        s.publish()?
        assert s.lsn_durable() == xf.Lsn { raw: 2 }

        // Applied in memory, not published before closing (simulating a crash).
        let w3 = xf.Batch {
            writes: [.Put { key: std.bytes.of_str("k3"), value: std.bytes.of_str("v3") }],
            is_checkpoint: false,
        }
        s.apply(xf.Lsn { raw: 3 }, w3)?
    }

    // 2. Reopen and replay every log record after `s.lsn_durable()`.
    let log = xf.disk.LogRange { trimmed: zero, highest: xf.Lsn { raw: 3 } }
    let s = xf.disk.Store.open(dir, log, options)?
    defer xf.disk.Store.close(move s)

    assert s.lsn_durable() == xf.Lsn { raw: 2 }
    assert s.get(std.bytes.of_str("k3"))? is .None

    let w3 = xf.Batch {
        writes: [.Put { key: std.bytes.of_str("k3"), value: std.bytes.of_str("v3") }],
        is_checkpoint: false,
    }
    s.apply(xf.Lsn { raw: 3 }, w3)?
    assert s.get(std.bytes.of_str("k3"))? == .Some(std.bytes.of_str("v3"))
}
```

At program startup, wire the real OS layers in `main` (Blood restricts providing FFI-backed layers such as `RealFiles` / `SyncCall` to `main` or tests):

```blood
pub fn main() -> u8 {
    provide { xf.disk.RealFiles, xf.disk.DiskLock.Real, Plain } {
        try { step_two("/tmp/xf-demo")?; 0u8 } catch { _ => 1u8 }
    }
}
```

**Takeaway:** Trim your log only up to `s.lsn_durable()`, never `s.applied()`. If a record fails with `RecordRefused.TooLarge`, apply an empty `xf.Batch { writes: [], is_checkpoint }` at the same LSN on every replica.

---

## Step 3: Linear Snapshots, `Scan.visit`, and Non-Blocking Reads

`Store.snapshot()` pins the latest applied LSN; `Store.reader()` creates a handle that other threads can use to take snapshots concurrently while one thread writes. Both `Snapshot` and `Scan` are `linear`.

`Scan.visit` lends borrowed `[u8]` views directly into your closure without allocating per pair. And `Snapshot.get_in_memory` does not even ask for `std.sys.Fs` in its `needs` clause—the compiler guarantees it cannot block on disk I/O:

```blood
pub fn step_three(mut s: xf.disk.Store)
    needs { xf.disk.DiskLock, std.sys.Fs, xf.Operators }
    fails { xf.disk.RecordRefused, xf.disk.Stopped, xf.SnapshotTooOld, std.sys.IoError, xf.Corrupt }
{
    let batch = xf.Batch {
        writes: [
            .Put { key: std.bytes.of_str("user:1"), value: std.bytes.of_str("ada") },
            .Put { key: std.bytes.of_str("user:2"), value: std.bytes.of_str("grace") },
            .Put { key: std.bytes.of_str("user:3"), value: std.bytes.of_str("linus") },
        ],
        is_checkpoint: false,
    }
    s.apply(xf.Lsn { raw: 1 }, batch)?

    let snap = s.snapshot()
    defer xf.disk.Snapshot.release(move snap)

    // Non-blocking read: fails with `WouldBlock` instead of touching the filesystem.
    let val = snap.get_in_memory(std.bytes.of_str("user:1")) catch {
        xf.disk.WouldBlock {} => snap.get(std.bytes.of_str("user:1"))?
        e => fail e
    }
    assert val == .Some(std.bytes.of_str("ada"))

    // Forward scan in `[from, to)` borrowing each key and value via `visit`.
    let scan = snap.scan(std.bytes.of_str("user:"), std.bytes.of_str("user;"))?
    defer xf.disk.Scan.close(move scan)
    let count: u64 = 0
    while true {
        let got = scan.visit(65_536) { _key, _value => count += 1 }?
        if got == 0 { break }
    }
    assert count == 3
}
```

**Takeaway:** `Snapshot.get_in_memory` and `Scan.visit_in_memory` run the exact same engine read path under an internal `MemoryOnly` layer—no separate code path to drift out of sync.

---

## Step 4: Merge Operators, Compaction Filters, and Law Checking

Implement `xf.Operators` as a Blood `layer`. Every operator must satisfy associativity, filter consistency, and the non-expanding length law (`result.len() <= older.len() + operand.len()`). `xf.operators_obey` checks all three laws for any inputs:

```blood
priv fn u64_le(bytes: [u8]) -> u64 {
    assert bytes.len() == 8
    let out: u64 = 0
    for i in 0..8 { out |= bytes[i].to_u64() << (i * 8) }
    out
}

priv fn bytes_le(n: u64) -> Vec<u8> {
    let out: Vec<u8> = []
    out.push_u64_le(n)
    out
}

/// 8-byte wrapping counter; reads hide zero values and bottom-level compaction drops them.
pub layer Counter: xf.Operators {
    fn id() -> u64 { 1 }
    fn apply(_key: [u8], value: Option<[u8]>, operand: [u8]) -> Vec<u8> {
        let base = if value is .Some(v) { u64_le(v) } else { 0 }
        bytes_le(base.wrapping_add(u64_le(operand)))
    }
    fn combine(_key: [u8], older: [u8], newer: [u8]) -> Vec<u8> {
        bytes_le(u64_le(older).wrapping_add(u64_le(newer)))
    }
    fn keep(_key: [u8], value: [u8]) -> bool { u64_le(value) != 0 }
}

pub fn check_counter_laws() {
    provide { Counter } {
        let k = std.bytes.of_str("hits")
        assert xf.operators_obey(k, bytes_le(10), bytes_le(2), bytes_le(3), bytes_le(5))
    }
}
```

**Takeaway:** Bump `id()` whenever operator behavior changes. Opening an existing store with a different `id()` fails immediately with `StoreRefused.WrongOperators`.

---

## Step 5: Helper Loans, Live Exports, and Swappable Fault Injection

Two final primitives make `xf` fit into replicated services:

1. **Lending work off the writer thread (`Loan`):** `Store.lend()` returns a `linear` `Option<xf.disk.Loan>`. A helper thread calls `loan.advance(bytes)` (which compacts tables and publishes waiting roots under `DiskPermit`) until it returns `true`, and the writer calls `s.take_back(move loan)?`. On shutdown or error, `s.give_up(move loan)` returns an unfinished loan safely.
2. **Incremental verified exports (`Export`):** `Store.export()` pins the published root and returns immediately; another thread calls `ex.copy_to(exports_dir)?` while writes keep running, and another node calls `xf.disk.Store.import(exports_dir, root, replica_dir, log, options)?`—verifying every byte against the trusted `xf.Root`.

```blood
pub fn step_five(mut primary: xf.disk.Store, exports_dir: str, replica_dir: str)
    needs { xf.disk.DiskLock, std.sys.Fs, xf.Operators }
    fails {
        xf.disk.RecordRefused, xf.disk.Stopped, xf.disk.ExportUnderway,
        xf.disk.ExportRefused, xf.disk.StoreRefused, std.sys.IoError, xf.Corrupt,
    }
{
    // Lend any pending compaction/publish step and advance it to completion.
    if primary.lend() is .Some(loan) {
        let is_done = false
        while !is_done { is_done = loan.advance(262_144) }
        primary.take_back(move loan)?
    }

    // Export the published root incrementally.
    let ex = primary.export()?
    defer xf.disk.Export.release(move ex)
    let root = ex.root()
    let _ = ex.copy_to(exports_dir)?

    // Bootstrap a second replica from the verified export.
    let log = xf.disk.LogRange { trimmed: root.lsn, highest: root.lsn }
    let replica = xf.disk.Store.import(
        exports_dir,
        root,
        replica_dir,
        log,
        xf.LocalOptions.small_partition(),
    )?
    defer xf.disk.Store.close(move replica)

    assert replica.root_published() == root
}
```

And to test your own service's recovery loop under power loss, failed `fsync`, or `ENOSPC`, you do not change a line of your application code: replace `provide { xf.disk.RealFiles, ... }` with a faulty `std.sys.Fs` layer (see `disk/tests/faulty_disk_tests.blood` and `disk/tests/simulation_tests.blood`).

**Next:** Read [INTEGRATING.md](INTEGRATING.md) for the six caller duties and error matrix, [ARCHITECTURE.md](ARCHITECTURE.md) for the 18-layer codebase map, or [PAPER.md](PAPER.md) for the compaction proof, Blood's compile-time guarantees, and RocksDB benchmarks.
