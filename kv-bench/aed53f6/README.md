# kv-bench

Runs the same work on four embedded key-value stores, and fails unless all of them give the same
answers.

| `--engine` | Store | How it is linked |
|---|---|---|
| `xf` | [`xf`](../xf-static), an LSM tree under an external log | path `../xf-static/rust`; the commit is printed with each result |
| `rocksdb` | RocksDB, an LSM tree | crate `rocksdb` 0.25.0 |
| `fjall` | fjall, an LSM tree in Rust | crate `fjall` 3.1.13 |
| `heed` | LMDB, a B-tree in a memory map | crate `heed` 0.23.1 |

## Run it

It takes Linux, Rust, `clang`, and the `blood` that `../xf-static` needs.

```sh
cargo build --release
target/release/kv-bench --scale smoke        # all engines and patterns, in under a minute
target/release/kv-bench --help
```

Smoke runs only show that everything works. Their numbers are too small and too noisy to compare.

For numbers, run the full scale alone on the machine, through the lock that the `xf` benchmarks use:

```sh
BENCH_LOCK_DIR=$HOME/.local/state/xf-bench-lock \
  ../xf-static/trial/bench-lock run "$USER" "kv-bench full" \
  target/release/kv-bench --scale full --engine all --pattern all
```

The lock only holds back those who use it, so check `uptime` first. The load at the start is printed
with the results. `--data DIR` chooses the disk to measure, which must not be a `tmpfs`.

Tables go to `results/`: a `.md` with the run of median throughput for each engine, and a `.tsv` with
every run. The full scale runs each engine three times, and a different engine begins each time.

## What it measures

Keys have 16 bytes. Values have 128, half of which compress.

| `--pattern` | Work at full scale |
|---|---|
| `memtable-get` | Gets from 50,000 keys that were just written and not flushed, on 1 and 8 threads |
| `cached-get` | Gets from 200,000 keys in tables, all in the cache, on 1 and 8 threads |
| `cold-get` | Gets from 1,400,000 keys (192 MiB) with a cache of 8 MiB, on 1 and 8 threads. The page cache is emptied before each phase |
| `missing-get` | The same store, asked for keys that lie between those that are there |
| `scan` | Scans of 100 pairs from random places, and of the whole store |
| `insert` | 1,600,000 new keys in batches of 16, in random and in sequential order, with a checkpoint every 10,000 batches |
| `mixed-open-loop` | 4,000 batches of overwrites and 40,000 gets a second for 30 seconds, on 1 and 4 threads, while the store compacts |

What some columns mean:

- **op / timed:** what `ops/s` counts, and what one latency covers.
- **ckpt:** the time for one checkpoint. `ops/s` includes checkpoints, and the latencies of `insert`
  do not.
- **peak RSS:** `VmHWM` of the process, from its start, so it includes loading the data. **anon** is
  what it had at the end of the phase without mapped files.
- **disk:** blocks in use at the end of the phase. Holes in sparse files do not count.
- **read, written:** what the process moved from and to the disk during the phase. If `cold-get`
  shows nothing read, it was not cold. Both rows of `mixed-open-loop` show the same traffic.

In `mixed-open-loop`, operations arrive on a fixed schedule, and latency counts from the arrival. An
operation that waits behind a slow one, or behind a checkpoint, counts that wait. If `ops/s` is below
the rate, the store did not keep up.

## How answers are checked

- **Every get and scan** goes into a digest, with the number of the question. The program works out
  the right digest without any store, and a different one fails the run.
- **After `insert` and `mixed-open-loop`,** the store is closed and opened again, and the digest
  covers all that it holds.
- **During `mixed-open-loop`,** what a get may see depends on timing. So each one is checked by
  itself: the value must be whole, and no older than the last write that finished before the get.
- **At the end,** the digests of all engines are compared for each phase. An engine without a result
  counts as wrong. The program then exits with 1.

Nothing here cuts the power, so what a checkpoint promises is taken from each store's documentation.

## What is the same for all

- **Durability.** The caller is assumed to have a log. A write need not be durable when it returns,
  and everything before a checkpoint must be when that returns.
- **Freshness.** Each get sees all writes that finished before it. So LMDB begins a transaction for
  each get. A program that can do many reads in one transaction would pay less.
- **Copies.** Each get copies the value into the caller's buffer.
- **Memory.** The three LSM trees get a cache of 64 MiB, or 8 MiB where the table above says so, and
  memtables of 32 MiB. Their indexes and filters stay in memory outside of the cache.
- **Tables.** The LSM trees use LZ4 on every level and blocks of 4 KiB, which is what RocksDB and
  fjall do by default and the size of a page in LMDB. The default of `xf` is 16 KiB: see
  `--block-kib`. RocksDB and fjall get Bloom filters of 10 bits a key. `xf` chooses its own.
- **Processes.** Each engine runs each case in a new process, on a new store.

Time spent on making keys, hashing answers and reading the clock is in `ops/s` for all engines alike.
It makes fast stores look closer together than they are.

## What is not the same

- **LMDB has no cache to limit.** It reads through a memory map, and the system's page cache holds as
  much as fits. So the 8 MiB limit does not apply to it, and its peak RSS includes pages that the
  system could take back. Compare `anon` too. It also reads ahead on the first cold gets, which
  soon brings in the whole file. The LSM trees read through the page cache as well, so `cold-get`
  gets warmer as it goes on.
- **LMDB is less safe between checkpoints.** It runs with `NO_SYNC` and `WRITE_MAP`, the fastest
  setting. A power loss can then damage the whole store, also what an earlier checkpoint had made
  durable. The others are designed to come back at a checkpoint. A crash of the program alone harms
  none of them.
- **fjall always writes a journal.** It cannot be turned off. It is left unsynced until a checkpoint,
  which then only syncs the journal. In `xf` and RocksDB, a checkpoint writes the memtable as a
  table. So fjall's checkpoints do less, and it writes data twice.
- **`xf` compacts in a checkpoint.** It finishes all work of the current cycle first, because
  replicas must agree on the result. Early checkpoints are its worst case. A program that lets
  cycles end by themselves would not see these pauses.
- **Threads.** RocksDB gets two background jobs and fjall two workers. `xf` has one helper thread at
  most, and LMDB none.
- **Compression.** LMDB has none, so it takes more disk space.

Before reads are measured, each LSM tree writes out its memtable and finishes the compaction that it
owes, except in `memtable-get`. None is asked to compact everything into one level.

## The code

- [`src/engines/`](src/engines/mod.rs): the `Engine` and `Reader` traits, and a file for each store
  with all of its settings.
- [`src/cases.rs`](src/cases.rs): the workloads, and how much each scale does.
- [`src/data.rs`](src/data.rs): keys, values and digests.
- [`src/measure.rs`](src/measure.rs), [`src/report.rs`](src/report.rs): numbers from the system, and
  tables.
- [`src/main.rs`](src/main.rs): options, and a process for each case.
