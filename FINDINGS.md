# What the comparison with RocksDB taught us

`xf` ran beside RocksDB on what a Restate partition does, to learn where the gap between them comes
from. Everything here is measured unless it says *estimate* or *not measured*.

## In short

- **RocksDB is 1.7 to 2 times as fast on local NVMe, and 2.8 to 2.9 times on EBS.** Before the work
  on scans and pauses, it was 6 to 7 times as fast on NVMe, and 4 to 5 on EBS. RocksDB also leaves
  work for after the clock stops, 4 to 8 seconds of it. With that counted, it is 1.3 to 1.5 times as
  fast on NVMe, and 2.3 to 2.4 on EBS.
- **`xf` slows down as it runs, which those figures hide.** Over 3,000,000 records on NVMe it went
  from 12,700 a second to 9,500, while its files grew by 36% around the same amount of data. See
  [Longer runs](#longer-runs). This is the first thing to look into.
- **On NVMe, two thirds of what is left in short runs is in commits,** where `xf` compacts and
  RocksDB does not. `xf` takes less CPU time in all, but on the one thread that applies records.
- **On EBS, a third to a half of what is left goes away when RocksDB does not compress.** Whether
  compression would do as much for `xf` is *not measured*.
- **Pauses are the largest gap.** At 1,000 records a second, one record in a thousand waits 43 ms or
  more in `xf` on NVMe, and 1.3 ms in RocksDB. Close to the most that `xf` can do on EBS, records
  queue for up to a second.
- **We found little that the design rules out fixing.** Compression, filters, more threads and
  another choice of what to compact all fit stores that must be equal. But they are new versions of
  the protocol where they change what is stored.
- **Equal stores work,** which RocksDB cannot offer: a store imported from an export replays the log
  to the same root hash as the store that it came from.

## What was compared

[`compare/README.md`](compare/README.md) describes the work, the settings of RocksDB and their
limits, and [`compare/results/`](compare/results) has the output of every run. In short:

- One partition, one request to Restate recorded once and played by many at a time, with reads that
  see the transaction's own writes. Each log record writes about 900 bytes.
- 200,000 finished requests are kept. A run ends with 1.7 GiB of files for `xf`, 0.8 for RocksDB,
  and 1.5 to 1.6 for RocksDB without compression. Then 400,000 records are measured, in which each
  request that finishes removes an old one.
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

RocksDB flushes and compacts in the background, and is not done when the clock stops. `xf` puts no
compaction off, though what is in its memtable is not in its files yet. Counting the time that
RocksDB then takes to catch up, and to flush its own memtable:

| RocksDB's speed divided by that of `xf` | typical | busy | follower |
|---|---|---|---|
| NVMe, as measured | 1.9 | 2.0 | 1.7 |
| NVMe, with catching up | 1.5 | 1.3 | 1.4 |
| EBS, as measured | 2.8 | 2.9 | 2.9 |
| EBS, with catching up | 2.4 | 2.3 | 2.4 |

The first is what a partition sees while the disk and other CPUs have time to spare. The second is
closer to what can be kept up.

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
  two keys. Reading only the part that is needed and several smaller changes, made scans five times
  as fast on NVMe.
- **Commits are now most of the gap on NVMe:** 9 of 14 seconds. `xf` compacts inside `apply`, while
  RocksDB flushes and compacts on other threads. Half of the calls to `apply` take 7 µs or less,
  which would add up to 3 of their 11 seconds. *Estimate:* most of the rest is compaction, and
  building, hashing and syncing tables. No timer in the store tells them apart yet.
- **On EBS, waiting for the disk is most of the time:** the thread computes for less than a third of
  it. Without compression RocksDB waits too: it took 58 seconds, and 30 to 40 with it. That is 18 to
  28 of the 54 seconds between the two engines. Half of each value here compresses very well, and
  RocksDB still read 1.4 GiB from the disk with compression, so this may not carry over to `xf`.
- **Gets are no longer behind** those of RocksDB without compression, though `xf` has no filters.

### Longer runs

The runs above measure 30 seconds on NVMe, and 85 on EBS. One of `xf` on NVMe went on for 3,000,000
records. Seconds that belong wholly to the measured part, about 250,000 records at a time:

| records | records a second | read from the disk, for each record | files, on average |
|---|---|---|---|
| at the start | 12,700 | 5.7 kB | 1,660 MiB |
| after 1,000,000 | 12,000 | 6.8 kB | 1,810 MiB |
| after 2,000,000 | 9,800 | 8.9 kB | 2,030 MiB |
| at the end | 9,500 | 10.1 kB | 2,250 MiB |

- **The data did not grow.** The store holds 8.15 million pairs after 400,000 records, and 8.18
  million after 3,000,000. By the sizes in the script, that is 1.57 and 1.58 GiB.
- **Four fifths of the added time is in reads:** 14 of 18 µs for each record.
- **What grows is what was deleted.** Level 2 may hold 1 GiB before anything has to move to level 3,
  where deletions take effect, and all data together is 1.6 GiB. In a run in memory on another
  machine, about half of the entries in level 2 became deletions, and it stayed near 880 MiB, below
  its limit, so level 3 kept what they hide. There the growth ended after about 3,500,000 records.
  Also, of the tables that could move, `plan.blood` takes the cheapest to merge, whatever they
  delete. RocksDB sizes its levels from the deepest one up, and compacts tables with many deletions
  early.
- **RocksDB did 2,000,000 records at 22,200 a second,** and ended with 819 MiB, about as after
  400,000. Over its first 2,000,000 `xf` did 11,300, so RocksDB was twice as fast. Whether RocksDB
  slowed down within that run was not recorded.
- **Not measured:** whether `xf` levels off. Replacing every request that is kept takes about
  5,000,000 records. TODO: runs of 8,000,000 with both engines, on both disks.

A profiler ran during a part of both.

## Pauses

At 1,000 records a second, from when a record arrives until it is committed, in milliseconds:

| 99% / 99.9% / worst | `xf` before | `xf` after | RocksDB |
|---|---|---|---|
| NVMe | 36 / 210 / 244 | 3.0 / 43 / 73 | 0.6 / 1.3 / 2.0 |
| EBS | 96 / 260 / 302 | 17 / 80 / 106 | 2.4 / 5.5 / 24 |

At 4,000 a second, which on EBS is close to the most that `xf` can do:

| half within / 99% / 99.9% / worst | `xf` after | RocksDB |
|---|---|---|
| NVMe | 0.08 / 29 / 65 / 74 | 0.07 / 1.0 / 1.8 / 6.3 |
| EBS | 78 / 1,007 / 1,102 / 1,102 | 0.07 / 62 / 193 / 205 |

- **Close to its limit, `xf` queues.** On EBS no transaction took more than 104 ms, but records
  waited for up to a second, because pauses follow each other faster than the queue drains. Working
  ahead puts a cycle's compaction into its first quarter, which may add to this. *Not measured.*
- **The worst pauses are the ends of cycles.** One comes after every 32 MiB of writes. A run at
  1,000 a second has only three of them. The record that ends a cycle takes 56 ms on NVMe and 75 ms
  on EBS, most of it to copy the memtable out and build and sync its tables. `publish` adds 11 and
  24 ms.
- **The next worst take 10 to 40 ms.** *Estimate:* these build and sync a table of 8 MiB.
- **This workload has no checkpoint records.** With files in memory, working ahead took the typical
  checkpoint from about 190 to 22 ms, and the slowest from about 610 to 410 ms. The target is 100
  ms. On disk, with `trial measure`, the typical checkpoint takes 30 ms on NVMe and 51 on EBS, and
  the slowest 0.9 and 3.2 seconds.

## Bytes written

For each byte received, over a whole run, which includes filling the store:

| `xf` | RocksDB | RocksDB, not compressed |
|---|---|---|
| 6.0 | 2.8 | 5.0 |

So most of this gap is compression too, for values that compress this well. Filling is 92% of the
bytes received. RocksDB also merges two memtables into each flush, and two flushes at a time into
level 1. The steady part of a run is too short to compare: `xf` writes the same in every cycle, but
RocksDB can put its compaction off until later.

## Exports

From the trials of exports, on an EBS volume that others were using. They store what this comparison
writes, but with another merge operator and without its reads. [DESIGN.md](DESIGN.md#sizing) has the
details:

- **A new process imports a root, replays the rest of the log and ends in the same root hash,** for
  two workloads of 4 and 5 GiB of writes.
- **Later exports copy only what changed.** For what Restate does, that is 262 MiB (the median) for
  each 64 MiB of new writes, with a store of 1.7 GiB: 17% of a root on average. Below about 150 to
  200 MiB, an export shares nothing with the one before.
- **Importing 0.9 GiB took 12 to 18 seconds,** because it copies the whole store before it opens.
- **It survives crashes.** In 180 lives of a store with 68 kills on LazyFS, all 893 exports that
  were reported as done survived.
- **Unfinished:** an interrupted export or import starts over, damage inside a file of an export
  shows only on import, one machine at a time can export to a directory, and Rust cannot call it
  yet. [FAULTS.md](FAULTS.md#exports) has the remaining gaps in crash safety.

## What the design costs

**Because stores must be equal at every root:**

- **What decides the contents of a table is part of the protocol:** operators, settings, what to
  compact, and later a compression library. A change to any of them needs a new version, and all
  replicas have to switch at the same record.
- **Tables are named by their contents,** so every one is hashed: about 14% of the CPU samples of a
  [profile](compare/results/e363782/long/profile.txt) on NVMe. That meets the condition under which
  [DESIGN.md](DESIGN.md#alternatives-considered) wanted to reconsider it. It is also what makes
  roots comparable and exports share tables, so our advice is to keep it, and to make it cheaper.

**Because of the protocol that we chose,** which could change without giving up equal stores:

- **A cycle's compaction must be done by the cycle's end.** RocksDB can fall behind in a burst and
  catch up later. `xf` owes at most one cycle's work, but it pays on time, whatever else the machine
  is doing. That bounds the work, not how long a record waits.
- **A checkpoint right after another cannot be prepared for,** because there was no time to work
  ahead. How much it must do depends on what the last cycle left, up to a whole cycle's work.

## Unfinished work

In the order that these measurements suggest. The gains are *estimates*.

1. **Stop the store from growing and slowing down.** A fix is being measured. Candidates are levels
   whose sizes follow the data (question 3 in [DESIGN.md](DESIGN.md#open-questions)), and a choice
   of tables that prefers deletions. Reads and exports gain from both.
2. **Read less.** A finished request is removed after scans of its journal, a quarter of which never
   find anything, where RocksDB has filters. `Memtable.find` also combined all versions of a key,
   which `d4ce4f4` fixed after these runs.
3. **Shorten the queues under load.** Measure several rates, with and without checkpoints, and with
   less working ahead.
4. **Compress blocks.** It should write and read fewer bytes. Try it with values that compress less
   than these.
5. **Compact and build tables on other threads.** What a job writes depends only on its inputs, so
   replicas stay equal whichever thread runs it. At best this takes 8 of the 12 seconds of commits
   on NVMe off the partition's thread. First add timers that show what those seconds are, and see
   what is left of the gain when other partitions use the CPUs.
6. **Sync tables outside `apply`.** This shortens pauses in the middle of a cycle, but must not move
   them all to `publish`.

**Tried and left out: reading ahead for compaction.** With `trial measure` and 2 GiB of records, the
mean of two runs took 5% less time on EBS (221 s, from 233) and 6% more on NVMe (80 s, from 76). The
99% of ordinary records rose from 1.6 to 2.4 ms on EBS, past the target of 2 ms, and the typical
checkpoint stayed at 50 and 30 ms. On this comparison's workload it changed nothing on NVMe: 10,700
records a second without it and 10,500 with it, over 3,000,000.

## How far to trust this

- **One run for each figure.** RocksDB's own results differed by up to 32% between two runs on EBS,
  and 7% on NVMe. Differences smaller than that mean nothing here.
- **The machine was shared for part of the earlier runs on EBS.** Someone else ran short benchmarks
  between 21:46 and 22:40 UTC. They overlap two of the runs that the tables use or that we compared
  with them: RocksDB without compression, 2 records a transaction, and the first run of compressed
  RocksDB, 40 seconds against 30 when repeated. The run with 8 records a transaction and without
  compression had the machine to itself, and says the same: 7,316 records a second. All of "after"
  ran later, and so did both long runs. To be repeated.
- **Short runs.** Steady parts of 400,000 records replace less than a tenth of the store.
- **One recorded request.** The mix of requests, the payloads of 512 bytes to 1 KiB, and that half
  of each value compresses away are *estimates*. How much compression gains depends on them.
- **Not quite what Restate does by default.** It commits up to 32 records at a time, writes its
  position in the log once for each commit, and has the indexes that we recorded turned off. Here
  followers take 128, every record has its position, and the indexes are on: about 6% and 14% of the
  bytes. Both engines get the same.
- **One size of store against one size of memory.** How the gap changes with a store that is much
  larger, or fits, is *not measured*.
- **One partition.** Many of them share the disk and the CPUs, and `xf` then uses a thread for each.
  RocksDB's background threads would no longer be free. *Not measured.*
- **The preset of `xf` was never tuned,** and RocksDB has the defaults of Restate. Giving RocksDB as
  much memory as `xf` changed its throughput by less than 20%.
