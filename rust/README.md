# `xf` for Rust

An embedded, ordered key-value store for programs that already have a log. The log is the only one:
after a crash, the program replays what the store had not made durable. Replicas that apply the same
records hold the same bytes, and comparing one hash shows it. [DESIGN.md](../docs/DESIGN.md) has the
rest.

This is an experiment. The interface and the files change without notice.

## Build

It takes Rust, `clang` (16 or newer on Linux x86-64, 18 or newer on Linux ARM64), and the version
of [Blood](https://github.com/anomalyco/blood) that `workspace.blood` names, with `blood` on the
path. [Try it](../README.md#try-it) says how to install that version. Then, in this directory:

```sh
cargo run --release --example words
```

This builds the store too, and links it into the program. The first build downloads one package,
which only the tests of the store use. To use the crate elsewhere, add it by Git, or by path if you
have a clone:

```toml
[dependencies]
xf = { git = "https://github.com/pcholakov/xf", tag = "v0.0.6" }

# An operator that panics can only stop its store if panics unwind, which is the default.
[profile.release]
panic = "unwind"
```

`Config::default()` has a smaller level 1 since 0.0.3: 64 MiB, and not 128. A store keeps
the limit that it was created with. Replicas need equal values, so agree on them when a store is
created. Version 0.0.6 writes formats `XFM8` and `XFT5` and refuses stores of 0.0.5 and earlier.

## Use

[`examples/words.rs`](examples/words.rs) has a merge operator, a transaction, a scan, and an export
that another store is made from. `cargo doc --open` describes every call. In short:

- **`Store`** applies records, on one thread at a time. `start_helper` moves most of its work to
  another. With a helper, `seal` applies a checkpoint without waiting for its tables, `try_apply`
  and `try_seal` return `false` instead of waiting, and `progress` never waits. `Store::read_config`
  reads a store's verified manifest `Config` without locking or opening it (for sizing
  `EnvConfig::for_store` before `Store::open_in`), and `Store::config` returns the active `Config`.
  See [If the thread must not wait](../docs/INTEGRATING.md#if-the-thread-must-not-wait).
- **`Snapshot`** and **`Scan`** read, on any thread. They lend the bytes they find until the next
  call (`Scan::peek` lends the next pair without advancing), so nothing is copied or allocated for
  it. Copy what must live longer.
- **`Reader`** gets single keys on any thread, without a snapshot when the answer is in memory and
  the key's versions fit in one lock slice; a multi-slice read takes a snapshot and can fail with
  `TooBusy` or `SnapshotTooOld`. It also takes snapshots for other threads. Give each thread a clone.
- **`Transaction`** reads writes that are not applied yet.
- **`Operators`** is what the program defines: how to merge, and which values to drop. Results go
  straight into the store's memory.
- **`Env`** is the memory that several stores share. By default, each store reserves what its memtables
  can take at most. With `EnvConfig::shared_memtables` they reserve nothing and share one pool, and
  `Store::apply` can fail with `MemoryFull`. Apply that same record again once other stores have given
  memory back. `Store::memtable_bytes` says what a store has, and `Store::trim_free_slabs` gives back
  what it keeps for its next memtable.
- **`Store::export`** and **`Store::import`** copy a store to another process or machine.

## What a call costs

A point read takes 20 to 45 ns longer than the same read inside Blood, and a scanned pair 10 ns.
[DESIGN.md](../docs/DESIGN.md#from-rust) has the numbers and says what is left, and `trial/cost.sh`
measures them.
