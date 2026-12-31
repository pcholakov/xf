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
- **Transactions read their own writes.** RocksDB uses its `WriteBatchWithIndex`, as in Restate. `xf`
  uses the `Transaction` of its Rust binding. The time for both is counted.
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
`batch`. That is how Restate forms batches, so use it to look at pauses. With many partitions, use
`stagger` too. All of them do the same work at the same pace, so without it they also flush at the
same time, and that does not happen on a real node.

[FINDINGS.md](FINDINGS.md) says what we make of it. [`summary.tsv`](summary.tsv) has a line for each
run, and the branch [`bench-results`][results] has all that they printed, by the commit of `xf` that
ran. `summary.sh` makes the one from the other.

[`waits.tsv`](waits.tsv) has the distribution of times for `xf` at `09c47fe`, shortly before 0.0.1,
and RocksDB 11.14.0, for charts. A run has the same name in `summary.tsv`, which has its CPU
seconds, what it wrote for each byte received, and what it read from the disk. In microseconds:

- **`steady`, `arrival`:** from when a record arrives until it is committed. Only runs with `rate`
  have it. Records there arrive on time whether or not the engine is ready, so a pause counts for
  every record that it holds up.
- **`steady`, `transaction`:** from the first read of a transaction to the end of its commit. In a
  run without `rate` the next one starts when the last has ended, so a pause counts only once.
- **`fill`, `transaction`:** the same while the store was filled, with 128 records a transaction.

The names of runs have `hard` for values that do not compress, `long` for 8,000,000 records at full
speed, `p24` for 24 partitions, and a number for the records a second in each partition. Those in
`cache-ebs` have 24 partitions and a limit on memory of 24 or 64 GiB.

## Every commit that could change the speed

`ledger.sh` runs two workloads that never change and adds a line for each to
[`ledger.tsv`](ledger.tsv), for the commit that it measured. It then prints that line beside the one
before it with the same work. The columns:

- **`work`:** 2 runs on one thread, and 3 has a helper thread. 1 is an older one that is too small to
  read from the disk now that blocks are compressed. Compare only lines of the same work.

- **Counts, for each log record:** instructions and cycles in the program, misses of the first and
  second cache, system calls, and bytes read from and written to the disk. They hardly depend on what
  else the machine does, so a small change means something.
- **Times and sizes:** the slowest 1% and 0.1% of transactions, the most memory, and the files at the
  end. The times are noisy. Look at them in `measure.sh` instead when they matter.
- **`contents`,** a digest of what the store holds at the end. It changes only with the workload.

The script never decides that a change is bad: a commit may cost instructions for a good reason, and
its message should say so. Nothing removes or edits a line. The gate checks that.

`phases.sh` says where the time goes: the memtable, reading for compaction, merging, encoding, BLAKE3,
writing, syncing, and waiting in system calls. It samples from outside, because the engine must not
read a clock.

Two runs of one commit differ by less than 0.001% in instructions, and by about 1% in cycles.

## What three cycles look like

[`cycles.tsv`](cycles.tsv) has a line for each record of three whole cycles, for charts. The store
does all its work on one thread, and holds 74 MiB in three levels. Its limits are those of
`Config.default()` at that commit divided by 32, with blocks of 4 KiB, so that a cycle is about 500
records of `trial/workload.blood`. The columns, all as they are after the record:

- **`progress`:** how far the cycle is, in steps of which 65,536 are a whole one. The first half of
  compaction can start at 4,096, and readers see what it made from 32,768 on.
- **`memtable_bytes`:** what the records of this cycle wrote, with writes that a later one replaced.
- **`flush_done`, `first_half_done` and `second_half_done`:** the bytes that each part of the cycle's
  work has read, and `flush_work` and so on are all that it has to. `-` is not planned yet.
- **`work_record` and `flush_record`:** what this record read for compaction, and flushed.
- **`flush_level_bytes` and `level_1_bytes` to `level_3_bytes`:** the tables that readers see.
- **`root_defined_lsn` and `root_published_lsn`:** the last record of either root.

A record that ends a cycle already shows the next one, with a `progress` of 0. Work runs ahead of the
records, so that a checkpoint finds less to do. The engine does not offer all of this, so the trace
is from [a patch][trace] of `c2744a1`, and is not updated with the engine.

## What a failed sync does

[`crash.tsv`](crash.tsv) has a line for each step of publishing one root, for a drawing that one can
step through. It comes from the model in
[`publish_order_tests.blood`](../engine/tests/publish_order_tests.blood), which the real store is
held to. Root 1 is durable, and root 2 needs one new table. There are three runs:

- **`publish`:** nothing goes wrong.
- **`failed_sync`:** the last sync fails. The store stops, opens again and writes the manifest once
  more, so that a power loss does no harm.
- **`sync_again`:** a store that breaks rule 2 of [FAULTS.md](../docs/FAULTS.md) syncs again instead.
  That succeeds without writing anything. The store reports root 2 and deletes the old tables. After
  the power loss neither root is there.

Each line has the state after its step. For the table and the manifest:

- **`table_file`, `manifest_file`:** `new` while the file has its temporary name, then `final`.
- **`table_bytes`, `manifest_bytes`:** where the newest contents are. `cache` is only in memory,
  `cache_clean` is only in memory and no later sync will write it, and `disk` is safe.
- **`table_name`, `manifest_name`:** the same for the final name in the directory.

And for the store:

- **`old_tables`:** those that only root 1 needs.
- **`root_seen`:** the root that opening would find now.
- **`root_on_disk`:** the root that it would find after a power loss that saves nothing unsynced.
- **`root_reported`:** the newest root that the caller was told is durable.
- **`store`:** the root whose records it has, or why it has none.

## RocksDB's settings

`src/rocks.rs` follows Restate's partition store at the same commit, with its default configuration.
By default it gets the memory that the partitions would have on a node with 2 GiB for 24 partitions:
85 MiB each, of which 36 MiB for memtables. `xf` uses `Config.default()`, with up to 64 MiB
of memtables and 64 MiB of cache. `memory=128` gives RocksDB as much.

All `xf` stores of a run share one `Env`, also with `group`. It has room for the memtables of every
store, and 64 MiB of cache for each partition, which any store may use. Runs before `Env` was wired
in here gave each store a cache of its own, so do not compare their memory or reads with later ones
as if only the engine had changed.

`shared=1` sets `EnvConfig::shared_memtables`, for `xf` and `group`. Stores then reserve no memory
for memtables, and take from the same total as they need it. The total is still what all of them
would reserve, so no record is refused, and the digests are those of `shared=0`. That is the default.

All partitions share one database, as they do in Restate unless `use_multi_db_layout` is on.
`split=1` gives each a database of its own, with at most one flush and one compaction at a time. The databases
share the cache, the limit on memtables, the limit on writes and the background threads. With
`split=1` there are as many of those threads as in the shared layout. Restate starts 2 for flushes
and 1 for compactions, and RocksDB adds more only when a single database may use more, so on a node
that only runs partitions all databases wait for those 3. `split=2` does the same.

## What to keep in mind

- **Estimated, not measured:** the mix of requests, the payloads of 512 bytes to 1 KiB, how many
  objects there are, and that half of each value is random. Real payloads may be much larger.
  `random=100` gives data that does not compress.
- **The page cache.** Both engines read through Linux's page cache. Limit it, for example with
  `systemd-run -p MemoryMax`, or a store that fits in memory says nothing about reads from disk.
- **Compression.** Both engines compress. `compression=0` turns that off in RocksDB.
- **Threads.** `xf` does all its work on the partition's thread, or gives table building to one
  more with `helper=1`, as in `measure.sh`. RocksDB flushes and compacts on others, so compare the
  CPU seconds too.
- **Durability.** `xf` syncs its files when a cycle ends. RocksDB syncs them when it flushes. In both,
  a transaction is not durable when it commits, because the caller has a log.
- **Restate itself is not here:** no decoding, no other partitions' locks, no log.

[results]: https://github.com/pcholakov/xf/tree/bench-results/compare/results
[trace]: https://github.com/pcholakov/xf/blob/bench-results/compare/results/c2744a1/cycles/trace.patch
