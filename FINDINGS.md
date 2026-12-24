# What the comparison with RocksDB taught us

`xf` ran beside RocksDB on what a Restate partition does, to learn where the gap between them comes
from. Everything here is measured unless it says *estimate* or *not measured*.

## In short

- **RocksDB is 1.7 to 2 times as fast on local NVMe, and 2.8 to 2.9 times on EBS.** Before the work
  on scans and pauses, it was 6 to 7 times as fast on NVMe, and 4 to 5 on EBS.
- **`xf` slows down as it runs, which those figures hide.** Over 3,000,000 records on NVMe it went
  from 13,900 a second to 9,600, while its files grew by 45% around the same amount of data. RocksDB
  kept 22,200 over 2,000,000. See [Longer runs](#longer-runs).
- **On NVMe, most of what is left is where compaction runs, not how much work there is.** `xf` takes
  less CPU time than RocksDB, but all of it on the thread that applies records.
- **On EBS, between a third and a half of what is left goes away when RocksDB does not compress.**
  Its compressed store fits in the memory of these runs, and that of `xf` does not.
- **Pauses are the largest gap.** At a pace that both keep up with, one record in a thousand waits
  43 ms or more in `xf` on NVMe, and 1.3 ms in RocksDB.
- **Little of this is a limit of the design.** Compression, filters and more threads can all come
  without changing what makes stores equal. What the design does fix is that a cycle's work must be
  done by its end.
- **Equal stores work,** which RocksDB cannot offer: a store imported from an export replays the log
  to the same root hash as the store that it came from.

## What was compared

[`compare/README.md`](compare/README.md) describes the work, the settings of RocksDB and their
limits, and [`compare/results/`](compare/results) has the output of every run. In short:

- One partition, one request to Restate recorded once and played by many at a time, with reads that
  see the transaction's own writes. Each log record writes about 900 bytes.
- 200,000 finished requests are kept: 1.8 GiB of files for `xf`, 0.8 for RocksDB, and 1.5 to 1.6 for
  RocksDB without compression. Then 400,000 records are measured, in which each request that
  finishes removes an old one.
- An `i7i.4xlarge` with ext4, on its local NVMe and on a gp3 volume with 16,000 IOPS and 500 MiB/s.
  Memory is limited to 1 GiB with Linux's page cache.
- `xf` at `dabb8a8` is "before", and at `e363782` "after". RocksDB's code and settings are the same
  in both.
- **Both engines read the same bytes in every pair of runs,** and ended with the same contents.

## Throughput

Records a second:

| | `xf` before | `xf` after | RocksDB | RocksDB, not compressed |
|---|---|---|---|---|
| NVMe, typical leader, 2 records a transaction | 3,705 | 13,217 | 25,164 | 20,695 |
| NVMe, busy leader, 8 | 3,702 | 13,316 | 26,570 | 20,770 |
| NVMe, follower, 128 | 3,860 | 14,177 | 24,680 | 22,975 |
| EBS, typical leader, 2 | 2,434 | 4,725 | 13,181 | 6,909 |
| EBS, busy leader, 8 | 2,429 | 4,790 | 13,654 | 7,316 |
| EBS, follower, 128 | 2,546 | 4,761 | 13,801 | 6,751 |

RocksDB's figures are from the later set of runs, and those without compression from the earlier
one.

The size of a transaction hardly matters to either. Seconds for the 400,000 records of the typical
leader, by what the partition's thread was doing:

| | scans | gets | commits | all | CPU, all threads |
|---|---|---|---|---|---|
| NVMe, `xf` before | 53.8 | 25.0 | 27.9 | 107.6 | 97.9 |
| NVMe, `xf` after | 10.6 | 7.0 | 11.6 | 29.9 | 21.6 |
| NVMe, RocksDB | 7.2 | 5.0 | 2.4 | 15.6 | 24.6 |
| NVMe, RocksDB, not compressed | 8.0 | 7.3 | 2.6 | 19.0 | 18.9 |
| EBS, `xf` before | 92.0 | 35.3 | 35.8 | 163.9 | 102.9 |
| EBS, `xf` after | 47.9 | 15.2 | 20.3 | 84.2 | 26.5 |
| EBS, RocksDB | 14.4 | 11.8 | 2.7 | 30.0 | 27.2 |
| EBS, RocksDB, not compressed | 30.3 | 22.6 | 3.2 | 57.5 | 25.4 |

- **The first gap was a mistake of ours.** Every read unpacked a whole 16 KiB block to find one or
  two keys. Reading only the part that is needed made scans five times as fast on NVMe.
- **Commits are now most of the gap on NVMe:** 9 of 14 seconds. `xf` compacts inside `apply`, while
  RocksDB flushes and compacts on other threads. Half of the calls to `apply` take 7 µs or less,
  which would add up to 3 of their 11 seconds. *Estimate:* most of the rest is compaction, and
  building, hashing and syncing tables.
- **On EBS, waiting for the disk is most of the time:** the thread computes for less than a third of
  it. Without compression RocksDB waits too: it took 58 seconds, and 30 to 40 with it. That is 18 to
  28 of the 54 seconds between the two engines. That compression would do as much for `xf` is an
  *estimate*.
- **Gets are no longer behind** those of RocksDB without compression, though `xf` has no filters.

### Longer runs

The runs above measure 30 seconds on NVMe, and 85 on EBS. One of `xf` on NVMe went on for 3,000,000
records, for a profile:

| records | records a second | read from the disk, for each record | files |
|---|---|---|---|
| the first 250,000 | 13,900 | 5.0 kB | 1,560 MiB |
| about 1,000,000 | 12,000 | 6.8 kB | 1,860 MiB |
| about 2,000,000 | 9,800 | 8.8 kB | 2,010 MiB |
| the last 250,000 | 9,600 | 10.0 kB | 2,260 MiB |

The store holds 8.2 million pairs after 400,000 records and after 3,000,000, so the growth is not
data. *Estimate:* it is old versions and deletions that compaction has not reached yet, and they are
also why it slows down, with more to read and less of it in memory. It was levelling off, but whether it stops is *not measured*. RocksDB did
2,000,000 records at 22,200 a second and ended with 819 MiB, about as after 400,000. A profiler ran
during a part of both.

**So for a store that has run for a while, RocksDB is about 2.3 times as fast on NVMe.** This is an
*estimate*, from the last figure above. We have no such run on EBS, where reading more costs more.

## Pauses

At 1,000 records a second, from when a record arrives until it is committed, in milliseconds:

| 99% / 99.9% / worst | `xf` before | `xf` after | RocksDB |
|---|---|---|---|
| NVMe | 36 / 210 / 244 | 3.0 / 43 / 73 | 0.6 / 1.3 / 2.0 |
| EBS | 96 / 260 / 302 | 17 / 80 / 106 | 2.4 / 5.5 / 24 |

- **The worst pauses are the ends of cycles.** One comes after every 32 MiB of writes. The record
  that ends a cycle takes 56 ms on NVMe and 75 ms on EBS, most of it to copy the memtable out and
  build and sync its tables. `publish` adds 11 and 24 ms.
- **The next worst build and sync a table of 8 MiB** during compaction: 10 to 40 ms.
- **This workload has no checkpoint records.** With files in memory, working ahead took the typical
  checkpoint from about 190 to 22 ms, and the slowest from about 610 to 410 ms. The target is 100
  ms. *Not measured* on NVMe or EBS since the change.

## Bytes written

For each byte received, over a whole run, which includes filling the store:

| `xf` | RocksDB | RocksDB, not compressed |
|---|---|---|
| 6.0 | 2.8 | 5.0 |

So most of this gap is compression too. RocksDB also merges two memtables into each flush, and two
flushes at a time into level 1. The steady part of a run is too short to compare: `xf` writes the
same in every cycle, but RocksDB can put its compaction off until later.

## Exports

What the thread that built them measured, on an EBS volume that others were using:

- **A new process imports a root, replays the rest of the log and ends in the same root hash,** for
  two workloads of 4 and 5 GiB of writes.
- **Later exports copy only what changed.** For what Restate does, that is 262 MiB for each 64 MiB
  of new writes, or 17% of a store of 1.7 GiB. Below about 150 to 200 MiB, an export shares nothing
  with the one before.
- **Importing 0.9 GiB took 12 to 18 seconds,** because it copies the whole store before it opens.
- **It survives crashes.** In 180 lives of a store with 68 kills on LazyFS, all 893 exports that
  were reported as done survived.
- **Unfinished:** an interrupted export or import starts over, damage in the export directory shows
  only on import, one machine at a time can export to a directory, and Rust cannot call it yet.
  [FAULTS.md](FAULTS.md#exports) has the remaining gaps in crash safety.

## Limits of the design

These follow from stores being equal at every root. Changing them changes the protocol.

- **A cycle's compaction must be done by the cycle's end.** RocksDB can fall behind in a burst and
  catch up later. `xf` never owes more than one cycle, which rules out stalls that grow, but it pays
  on time, whatever else the machine is doing.
- **A checkpoint right after another still does a whole cycle's work.** Working ahead cannot help,
  because there was no time to. More threads would shorten it, but only a change of protocol removes
  it.
- **Every table is hashed.** Hashing was about 14% of the CPU samples of a profile on NVMe. That
  meets the condition under which [DESIGN.md](DESIGN.md#alternatives-considered) wanted to
  reconsider it. It is also what makes roots comparable and exports share tables, so our advice is
  to keep it.
- **Versions of anything that shapes a table are part of the protocol:** operators, settings and,
  later, a compression library.

## Unfinished work

In the order that these measurements suggest. What each would gain is an *estimate* from the tables
above.

1. **Find out why the store grows and slows down,** and tune when compaction reaches old versions
   and deletions. Reads and exports pay for them too.
2. **Compress blocks.** It helps the most on EBS: fewer bytes to read, and more of the store in
   memory. It should also bring the bytes written close to RocksDB's. The library's version must be
   pinned.
3. **Compact and build tables on other threads.** What a job writes depends only on its inputs, so
   replicas stay equal whichever thread runs it. This could take up to 8 of the 12 seconds of
   commits on NVMe off the partition's thread, and shorten the ends of cycles.
4. **Filters for prefixes.** A finished request is removed after four scans of its journal, one of
   which never finds anything. RocksDB's filters skip most tables for these.
5. **Sync tables outside `apply`,** which shortens the pauses in the middle of a cycle.
6. **Read ahead for compaction.** Being measured. TODO: its result on both disks.

## How far to trust this

- **One run for each figure.** RocksDB's own results differed by up to 32% between two runs on EBS,
  and 7% on NVMe. Differences smaller than that mean nothing here.
- **The machine was shared for part of the earlier runs on EBS.** Someone else ran short benchmarks
  between 21:46 and 22:40 UTC. They overlap two of the runs that the tables use or that we compared
  with them: RocksDB without compression, 2 records a transaction, and the first run of compressed
  RocksDB, 40 seconds against 30 when repeated. The run with 8 records a transaction and without
  compression had the machine to itself, and says the same: 7,316 records a second. All of "after"
  ran later, and so did both long runs. To be repeated.
- **Short runs,** with the effect that [Longer runs](#longer-runs) shows.
- **One recorded request.** The mix of requests, the payloads of 512 bytes to 1 KiB, and that half
  of each value compresses away are *estimates*. How much compression gains depends on them.
- **One size of store against one size of memory.** RocksDB's compressed store just fits in 1 GiB.
  With a larger store, it would read from disk too, and the gap on EBS would probably shrink.
- **One partition.** Many of them share the disk and the CPUs, and `xf` then uses a thread for each.
  RocksDB's background threads would no longer be free. *Not measured.*
- **The preset of `xf` was never tuned,** and RocksDB has the defaults of Restate. Giving RocksDB as
  much memory as `xf` changed its throughput by less than 20%.
