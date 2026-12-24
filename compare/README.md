# `xf` and RocksDB on what a Restate partition does

This program runs the same work against both engines, to learn where a gap between them comes from.
Matching RocksDB is not the point.

```sh
cargo build --release    # needs `blood` and `clang`
target/release/xf-compare xf DIR records=1000000 batch=2
target/release/xf-compare rocksdb DIR records=1000000 batch=2
```

Without arguments it explains its settings. `measure.sh` runs the whole comparison on one disk.
`cargo test --release` checks that both engines give the same answers. `steps DIR` in place of an
engine writes the records to a file in `DIR`, which the programs in `trial/` read as their workload.

## The work

- **Recorded.** `session.txt` holds what Restate reads and writes for one request, taken from a
  release build at `c9ec13e60`: the kinds and lengths of keys, the lengths of values, and which
  record of the log does what. The program interleaves many such requests, each with keys of its own.
- **Steady.** It fills the store until enough finished requests are retained. From then on, each one
  that finishes removes the oldest.
- **The same for both.** The stream depends only on the settings. The last lines of the output have
  digests of everything read and of the final contents. If they differ between two runs with the same
  `records`, `retained`, `active`, `objects`, `indexes` and `partitions`, one engine is wrong.
- **Transactions read their own writes.** RocksDB uses its `WriteBatchWithIndex`, as in Restate. For
  `xf`, `src/xf.rs` keeps the pending writes in a sorted map over a snapshot. The time for that is
  counted.
- **A transaction can span several records.** RocksDB writes them at once. `xf` gets each record on
  its own, because replicas may group records differently and must still build the same tables.

Restate reports the size of its write batches. These settings come near them, at about 900 bytes a
record:

| `batch` | bytes | stands for |
|---|---|---|
| 1 or 2 | 0.9 or 1.8 KiB | a typical leader, about 1 KiB |
| 4 to 8 | 4 to 7 KiB | busy leaders, 4 and 8 KiB on average |
| 64 to 128 | 57 to 114 KiB | followers, 60 and 140 KiB on average |

With `rate`, records arrive at a steady pace and a transaction takes those that are waiting, up to
`batch`. That is how Restate forms batches, so use it to look at pauses.

[`results/`](results) has the output of our runs, by the commit of `xf` that ran, and
[FINDINGS.md](../FINDINGS.md) says what we make of it.

## RocksDB's settings

`src/rocks.rs` follows Restate's partition store at the same commit, with its default configuration.
By default it gets the memory that the partitions would have on a node with 2 GiB for 24 partitions:
85 MiB each, of which 36 MiB for memtables. `xf` uses `Config.small_partition()`, with up to 64 MiB
of memtables and 64 MiB of cache. `memory=128` gives RocksDB as much.

## What to keep in mind

- **Estimated, not measured:** the mix of requests, the payloads of 512 bytes to 1 KiB, how many
  objects there are, and that half of each value is random. Real payloads may be much larger.
- **The page cache.** Both engines read through Linux's page cache. Limit it, for example with
  `systemd-run -p MemoryMax`, or a store that fits in memory says nothing about reads from disk.
- **Compression.** RocksDB compresses and `xf` does not. `compression=0` turns that off.
- **Threads.** `xf` does all its work on the partition's thread. RocksDB flushes and compacts on
  others, so compare the CPU seconds too.
- **Durability.** `xf` syncs its files when a cycle ends. RocksDB syncs them when it flushes. In both,
  a transaction is not durable when it commits, because the caller has a log.
- **Restate itself is not here:** no decoding, no other partitions' locks, no log.
