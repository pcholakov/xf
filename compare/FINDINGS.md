# What the comparison with RocksDB taught us

`xf` ran beside RocksDB on what a Restate partition does, to learn where the gap between them comes
from. Everything here is measured unless it says *estimate* or *not measured*.

## In short

- **Once both have settled down, `xf` is a little faster than RocksDB.** Over 8,000,000 records it
  does 20,000 a second on local NVMe, against 18,200, and 11,300 on EBS, against 9,100.
- **On a store that was just filled, RocksDB was ahead** when we last measured it: by 5 to 9% on
  NVMe, and 16 to 27% on EBS. It is also not done when the clock stops.
- **On `i7i.4xlarge` (`09c47fe`), RocksDB filled a store twice as fast.** `xf` took 122 seconds on
  NVMe for what RocksDB did in 66, and 12% more CPU time (174 against 71 on EBS). On `m9gd.2xlarge`
  with `dc4a3a9` and the smaller level 1, fill times are nearly equal (55.5 against 53.3 seconds).
- **After that, `xf` takes 31% less CPU time,** writes 27 to 33% less and reads a third as much from
  the disk. That holds with its second thread counted.
- **Values that do not compress change little.** `xf` is then 13% faster than RocksDB on NVMe and 19%
  on EBS, over 8,000,000 records.
- **At 1,000 records a second, the slowest records wait longer in `xf`.** On NVMe one in a thousand
  waits 1.4 ms or more, against 1.1. On EBS it is 4.7, against 3.5. The gap is wider for a large
  store.
- **Compression with filters gained the most,** then a second thread, levels that follow the data
  and shorter pauses: see [what changed](#what-changed).
- **With 24 partitions on 16 CPUs, `xf` does 206,000 records a second on NVMe,** and RocksDB 59,000
  in one database for all, which is Restate's default. With a database for each partition RocksDB
  does 196,000, so [most of that gap is the shared database](#why-the-shared-database-is-slow), and
  not the engine. On EBS `xf` does 91,000, the shared database 57,000 and split ones 164,000,
  [mostly for lack of memory](#why-ebs-is-slower).
- **A store eight times as large as memory** is as fast in both engines on NVMe. On EBS `xf` is then
  22% slower, because its scans read more blocks one after another.
- **Equal stores work,** which RocksDB cannot offer: a store imported from an export replays the log
  to the same root hash as the store that it came from.
- **In 0.0.2, one store is faster.** On another machine it does 32% more records a second at `4b6e164`
  than at `752be7c`, the commit before those changes. 24 stores at a fixed rate take 2.8 GiB of
  memory, and RocksDB 3.2. See [the runs](#002-on-a-faster-ebs-volume). The figures above are older.
- **At full speed on that volume, RocksDB does more with 24 stores:** 204,000 records a second with the
  rest of its compaction counted, against 129,000. The disk is probably the limit for both, and `xf`
  [writes more for each record](#24-stores-at-full-speed). That is `00b32c7`, before level 1 became
  smaller.
- **0.0.3 writes 19% less, because level 1 is half as large.** On the same machine as 0.0.2, one store
  does 27 to 33% more records a second. 24 stores at a fixed rate fill 17% faster, but one record in a
  hundred waits 1.18 ms or more, against 0.77. See [the runs](#003-with-a-smaller-level-1).
- **On AWS Graviton5 local NVMe (`m9gd.2xlarge`, Blood 0.0.30, `XFM8`/`XFT5`), one store does 44,860
  records a second against RocksDB's 30,093 (+49%)** with 47% less CPU after fill and 5.6× fewer
  disk reads. Across 24 aligned partitions (`stagger=0`), `Config::staggered(i, 24)` cuts arrival-to-commit
  p99.9 by 14–23× in paired runs (`27.8 → 1.93 ms` and `23.1 → 1.02 ms`) and flattens peak write
  seconds ~10× (`1,228–1,412` → `131–136 MB/s`). See [the runs](#007-on-aws-graviton5-nvme-m9gd2xlarge).

## 0.0.7 on AWS Graviton5 NVMe (`m9gd.2xlarge`)

*Measured* on 2027-01-01, on pre-release commit `dc4a3a9` (same `XFM8`/`XFT5` formats as `v0.0.7`,
before `4482791` simplified `engine/run_reader.blood`; Blood `0.0.30`, Clang `18.1.3`), beside RocksDB `11.14.0`. The machine is `devbox-arm`, an AWS
`m9gd.2xlarge` (8-core ARM Neoverse-V3, 7 vCPUs usable under cgroup `CPUQuota=700%`, 32 GiB RAM /
28 GiB usable, 474 GB local NVMe SSD with `ext4`). **Do not compare these figures with those of
`i7i.4xlarge` or `EPYC 9R45` below.** Each figure is from a single run, except the paired
`Config::staggered` test which ran twice in A-B-B-A order. Both engines returned identical read and
content digests in every pair.

### One store, `dc4a3a9` on local NVMe

With 1 GiB cgroup memory, `retained=200000`, `records=2000000`, `batch=2` (`long`), and paced at
4,000 rec/s (`records=400000`, `batch=32`):

| | `long`, `xf` | `long`, RocksDB | `paced`, `xf` | `paced`, RocksDB |
|---|---|---|---|---|
| records a second | **44,860** | 30,093 | 4,000 | 4,000 |
| seconds to fill / to settle afterwards | 55.5 / **0.0** | **53.3** / 10.5 | 57.5 / **0.0** | **47.6** / 0.0 |
| CPU seconds, filling / after | **73.5 / 64.5** | 110.0 / 122.6 | **76.6 / 15.0** | 103.4 / 21.3 |
| read from the disk after fill, MiB | **1,510** | 8,430 | **253** | 758 |
| written for each byte received, settled | **3.72** | 5.45 | 3.75 | **3.27** |
| files at the end, MiB | 1,081 | **787** | 1,032 | **828** |
| memory of the process at most, MiB | **185** | 235 | **180** | 228 |
| transaction 99% / 99.9% / worst, ms | **0.39** / 0.87 / 3.10 | 0.44 / **0.69 / 2.42** | **0.22 / 0.34** / 1.77 | 0.34 / 0.43 / **1.38** |
| arrival to commit 99% / 99.9% / worst, ms | — | — | **0.28 / 0.46** / 3.26 | 0.39 / 0.51 / **1.49** |

- **`xf` processes 49% more records a second than RocksDB** in `long`, using 47% less CPU after fill,
  32% less write amplification, 5.6× fewer disk reads, 50 MiB less peak RSS, and 0 s post-run settle
  time (versus 10.5 s for RocksDB).
- **RocksDB still has the lower single-store tail maximum** (`2.42` vs `3.10 ms` in `long`, `1.49` vs
  `3.26 ms` in `paced`).

### 24 stores at 24,000 rec/s (`retained=100000`, 13 GiB cgroup)

To fit the run window while keeping files larger than page cache, these runs halve `retained` from
200,000 to 100,000 and cut the cgroup memory limit from 24 GiB to 13 GiB (`batch=32`, `rate=1000`,
`records=200000`, `stagger=140000`, `memory=96`, `helper=1` vs RocksDB `split=1`). **Do not compare
with the 200k-retained 24-store rows below.**

| | `xf` | RocksDB, split |
|---|---|---|
| arrival to commit 99% / 99.9% / worst, ms | 0.48 / **1.87 / 16.8** | **0.41** / 2.03 / 25.4 |
| CPU seconds, filling / after | **907 / 226** | 995 / 290 |
| written for each byte received, settled | **3.41** | 4.33 |
| read from the disk after fill, MiB | 4,020 | **3,256** |
| memory of the process at most, MiB | **2,640** | 3,062 |
| files at the end, MiB | 13,760 | **10,072** |
| seconds to fill / to settle afterwards | 222 / **0.0** | **198** / 19.4 |

### 24 stores, `stagger=0`: unstaggered vs. `Config::staggered(i, 24)` (A-B-B-A)

With the benchmark's own fill stagger disabled (`stagger=0`), all 24 partitions start empty together.
The unmodified `compare/` binary at `dc4a3a9` uses `first_cycle_from: 0`; the staggered runs used a
temporary local harness patch (`XF_STAGGER_OF=24` calling `Config::default().staggered(i, 24)`),
alternating unstaggered (`a1`, `a2`) and staggered (`b1`, `b2`):

| | unstaggered (`a1` / `a2`) | `Config::staggered` (`b1` / `b2`) |
|---|---|---|
| arrival to commit 99%, ms | 4.72 / 2.36 | **0.48 / 0.39** |
| arrival to commit 99.9%, ms | 27.8 / 23.1 | **1.93 / 1.02** |
| arrival to commit worst, ms | 133 / 111 | **22.1 / 22.8** |
| busiest disk-write second after fill, MB/s | 1,228 / 1,412 | **131 / 136** |
| seconds to fill | 216.1 / 216.5 | 224.6 / 214.8 |
| CPU seconds after fill | 202.1 / 215.1 | 214.4 / 210.1 |
| written for each byte received (200 s window) | 3.02 / 3.02 | 3.36 / 3.36 |
| memory of the process at most, MiB | 2,543 / 2,539 | 2,540 / 2,537 |

- **`Config::staggered` cuts paired p99 by 6–10× (`9.9×` / `6.0×`), paired p99.9 by 14–23×
  (`14.4×` / `22.7×`), worst wait by ~5–6×, and peak disk-write seconds by ~10×**, with similar
  fill time and peak RSS across the two runs.
- **The 3.36 vs 3.02 write-amp difference likely reflects window alignment:** the 200 s steady window
  captured 163 cycle ends when staggered versus 144 when aligned, and written bytes scale with cycle
  ends inside a fixed window.

[`summary.tsv`](summary.tsv) has all ten lines under `dc4a3a9/m9gd-nvme`.

## 0.0.3, with a smaller level 1

*Measured* on 2026-12-31, on `a91f37b`, which has the engine of 0.0.3 without its last fix, to
[a level's share](../docs/DESIGN.md#choosing-what-to-compact). The machine, volume, workload, settings
and formats are those of [0.0.2 below](#002-on-a-faster-ebs-volume). Blood 0.0.23 compiled
`xf`. RocksDB did not run again: its figures are those of 0.0.2.

**Each figure of `a91f37b` is from one run,** and so is each of `4b6e164` and RocksDB, except in
`typical`, where they are medians of 3. `a91f37b` has all changes since `4b6e164`, and not only the
smaller level 1. One is `2ff750b`, which made [scans in memory](#calls-in-memory) twice as fast.

### Why level 1 became smaller

`Config.default()` now gives level 1 a limit of 64 MiB, and not 128. We had planned a stronger codec
for the deepest level first. Two experiments on 2026-12-31 changed that order. Both used one store with
the settings of `p24-full`: 200,000 requests retained and 1,000,000 records.

- **A codec gains little on this data.** The files of `xf` took 293 MiB more than those of RocksDB.
  RocksDB's Zstd and its blocks of 64 KiB explain only about 62 of them. In `compare/`, a value longer
  than 16 bytes is half random bytes and half a run of `x`. Shorter values are all random bytes, and
  merge operands are stored as the workload gives them. So a stronger codec can save little more. Real
  values may compress better: that is *not measured*.
- **Level 1 caused most of the writes.** Of the 4.53 bytes written for each byte received, 2.78 went
  to level 1. A cycle flushes about 14 MiB of entries, and merging them rewrote nearly all of level 1.
- **With 64 MiB, the store wrote 3.68 bytes for each byte received,** which is 19% less. No format
  changes. [DESIGN.md](../docs/DESIGN.md#sizing) has the other limits that we tried.

The limit is part of the configuration, so it changes roots. A store keeps the one that it was created
with. Replicas need the same one: a store made with the default of 0.0.2 and one made with that of 0.0.3
have different roots.

### One store, `a91f37b`

With 1 GiB of memory and 2 records a transaction. In these tables, *settled* also counts what a store
writes after the last record, to finish the compaction that it put off:

| | `typical`, `4b6e164` | `typical`, `a91f37b` | `typical`, RocksDB | `long`, `4b6e164` | `long`, `a91f37b` | `long`, RocksDB |
|---|---|---|---|---|---|---|
| records a second | 26,364 | 33,436 | 16,842 | 25,353 | 33,601 | 14,119 |
| the same, with the rest | 26,364 | 33,436 | 14,793 | 25,353 | 33,601 | 13,214 |
| seconds to fill the store | 82.7 | 65.6 | 47.6 | 82.6 | 65.6 | 49.7 |
| CPU seconds after that, all threads | 12.1 | 10.4 | 20.0 | 64.5 | 54.0 | 105.5 |
| read from the disk after that, MiB | 347 | 243 | 1,635 | 1,640 | 1,451 | 9,655 |
| written for each byte received, settled | 4.59 | 3.73 | 5.58 | 4.56 | 3.70 | 6.33 |
| files at the end, MiB | 1,009 | 1,029 | 788 | 1,110 | 1,077 | 785 |
| memory of the process at most, MiB | 181 | 183 | 265 | 185 | 181 | 266 |
| 99% of transactions, ms | 1.02 | 0.79 | 1.61 | 0.90 | 0.77 | 1.57 |
| 99.9% of transactions, ms | 2.88 | 1.90 | 3.41 | 4.59 | 1.70 | 2.82 |
| the slowest transaction, ms | 14.7 | 11.7 | 14.0 | 20.9 | 11.1 | 7.7 |

- **`xf` does 27% more records a second than at `4b6e164` in `typical`, and 33% more in `long`.** Part
  of the 33% may be noise. During that run of `4b6e164`, other programs used 2.7 cores and 25 MiB/s of
  the disk. During this one they used 0.07 cores and 2 MiB/s.
- **It fills a store 21% faster.** RocksDB is still ahead there, with 48 to 50 seconds against 66.
- **The slowest transaction of `long` still takes longer than in RocksDB,** 11.1 ms against 7.7. The
  99.9% time is now lower than in RocksDB, 1.70 ms against 2.82.

`paced` has 4,000 records a second and up to 32 in a transaction:

| | `4b6e164` | `a91f37b` | RocksDB |
|---|---|---|---|
| from arrival to commit, 99% / 99.9% / worst, ms | 1.15 / 2.36 / 5.89 | 0.79 / 1.31 / 2.94 | 2.23 / 51.38 / 62.01 |
| CPU seconds after filling, all threads | 13.7 | 12.7 | 16.3 |
| written for each byte received, settled | 4.59 | 3.73 | 3.73 |
| memory of the process at most, MiB | 179 | 178 | 275 |

### 24 stores at a fixed rate, `a91f37b`

`p24-1000-stagger`, with 24,000 records a second in all, 24 GiB of memory and a shared cache of 768 MiB:

| | `4b6e164` | `a91f37b` | RocksDB, split |
|---|---|---|---|
| seconds to fill the stores | 605 | 499 | 305 |
| CPU seconds, filling / after | 1,990 / 197 | 1,729 / 188 | 1,784 / 266 |
| written, filling / at the fixed rate, MiB | 355,032 / 19,308 | 283,331 / 15,583 | 157,269 / 21,737 |
| written for each byte received, settled | 4.62 | 3.73 | 5.81 |
| read, filling / after, MiB | 1,571 / 2,508 | 9,932 / 6,643 | 2,948 / 529 |
| files at the end, MiB | 24,565 | 23,807 | 19,323 |
| memory of the process at most, MiB | 2,876 | 2,838 | 3,233 |
| from arrival to commit, 99% / 99.9% / worst, ms | 0.77 / 1.28 / 10.72 | 1.18 / 1.93 / 8.49 | 0.28 / 0.37 / 6.60 |

- **RocksDB puts off some of its writes.** It wrote 5.21 bytes for each byte received while records
  arrived, and 5.81 settled. `xf` had nothing left to write.
- **It writes less and fills sooner.** Filling takes 17% less time and 13% less CPU time. `xf` writes
  20% less while filling and 19% less after. After filling it takes 5% less CPU time. The files are 758
  MiB smaller.
- **It reads more, and the slowest 1% of records wait longer.** After filling it reads 6,643 MiB,
  against 2,508. The 99% wait is 53% longer and the 99.9% wait 51%. Half of the records still wait 0.07
  ms or less, and the worst wait is shorter. RocksDB still has the shorter waits.
- **We do not know why it reads more.** Two causes are possible, and we have tested neither:
  - *Hypothesis: compaction reads more.* With a smaller level 1, data reaches level 3 sooner. In the
    experiment with one store, tables first moved into level 3 in cycle 51, and with the old limit in
    cycle 104. Compaction first read tables already there in cycles 59 and 119. After filling,
    compaction into levels 2 and 3 took in 31% more bytes. Those are bytes that it asked for, and not
    reads from the disk.
  - *Hypothesis: Linux's cache of files had less room.* That depends on what else runs. A first try of
    the same program read 62,825 MiB while filling, against 9,932 in this one. We do not know how much
    memory was free when `4b6e164` ran.

  To settle it, both commits have to run in turn on an idle machine, with the same free memory at the
  start of each run.

That first try has no line in `summary.tsv`. Other programs used 2.2 cores while it took its records at
the fixed rate.

### What is still to be measured for 0.0.3

- **24 stores at full speed.** Other programs used the disk and the CPU in both tries of
  `p24-full-stagger`, so neither counts. The [figures below](#24-stores-at-full-speed) are of `00b32c7`,
  with 128 MiB for level 1.
- **`shared_memtables`.** It is off by default, and no run of `compare/` turns it on.
- **Everything on NVMe.**
- **The two commits in turn** for `p24-1000-stagger`, as above.

In each workload, `xf` read the same and ended with the same contents as `4b6e164` and RocksDB. Other
programs used 0.07 cores on average in `typical` and `long`, 0.44 in `paced` and 0.16 in
`p24-1000-stagger`, and at most 8 MiB/s of the disk. [`summary.tsv`](summary.tsv) has the four lines,
under `a91f37b/devbox-ebs`. What the runs printed is not on `bench-results` yet.

## 0.0.2 on a faster EBS volume

*Measured* on 2026-12-30, on commits shortly before 0.0.2, with formats `XFM6` and `XFT4` and a helper
thread, beside RocksDB 11.14.0. The runs are of `xf` at `4b6e164`, and those of [24 stores at full
speed](#24-stores-at-full-speed) at `00b32c7`. Neither has `e0ee6e1`, which [holds less
memory](#memory-that-002-gives-back) and is not measured here. Blood 0.0.23 compiled `xf`.

The machine is `pavel-devbox`, with an AMD EPYC 9R45, 16 cores and 61 GiB of memory. Its gp3 volume
of 800 GB is reportedly configured for 600 MiB/s. In a test it wrote 667 MiB/s and read 601. **Do not compare these
figures with those of `09c47fe` below,** which come from an `i7i.4xlarge` with other disks. NVMe is
*not measured* here.

### One store

With 1 GiB of memory and 2 records a transaction. `typical` has 400,000 records and shows the median
of 3 runs, except for `752be7c`, the commit before these changes, which ran once. `long` has 2,000,000
records, and one run each:

| | `typical`, `752be7c` | `typical`, `4b6e164` | `typical`, RocksDB | `long`, `4b6e164` | `long`, RocksDB |
|---|---|---|---|---|---|
| records a second | 19,948 | 26,364 | 16,842 | 25,353 | 14,119 |
| the same, with the rest | 19,948 | 26,364 | 14,793 | 25,353 | 13,214 |
| seconds to fill the store | 124.2 | 82.7 | 47.6 | 82.6 | 49.7 |
| CPU seconds after that, all threads | 14.2 | 12.1 | 20.0 | 64.5 | 105.5 |
| read from the disk after that, MiB | 312 | 347 | 1,635 | 1,640 | 9,655 |
| written for each byte received | 4.28 | 4.59 | 5.58 | 4.56 | 6.33 |
| memory of the process at most, MiB | 180 | 181 | 265 | 185 | 266 |
| 99.9% of transactions, ms | 6.82 | 2.88 | 3.41 | 4.59 | 2.82 |

- **The engine is 32% faster in `typical`.** Machine, volume, workload and settings are the same for
  both commits. On the volume that this machine had before, `752be7c` was as fast as 0.0.1. We did not
  measure how much each later change gave.
- **`xf` does 57% more records a second than RocksDB in `typical`, and 80% more in `long`.** It takes
  about 40% less CPU time after filling, and in `long` it reads 83% less.
- **The result of RocksDB in `typical` depends on when it compacts.** Its three runs did 14,983, 16,842
  and 19,748. On the slower volume that this machine had before, it did 11,297, 26,412 and 26,668, and
  led in two of three. In the two fast runs it had put off more compaction: it had written 2.0 and 3.1
  bytes for each byte received. Trust `long` more.
- **RocksDB still fills a store faster,** in 48 to 50 seconds against 83.
- **In `long`, the slowest transactions take longer in `xf`:** 4.59 ms against 2.82 for 99.9% of them,
  and 20.9 against 7.7 for the worst.
- **`xf` writes 7% more than at `752be7c`, and two changes contribute.** We measured them apart in the
  [small soak](../trial/soak/README.md#the-small-soak), by what a checkpoint writes there. The split
  in these runs may differ.
  - *Smaller blocks, 63% of the increase there.* In `XFT4` a block ends before the entry that would
    make it too large, and not after it. The same tables take 2.8% more bytes in files.
  - *Shorter cycles, 37%.* In `XFM6` an entry counts 26 bytes towards the end of a cycle, and not 9. So
    cycles end sooner, and the store flushes and compacts more often: 13 cycles ended in `typical`,
    and 11 before. In return a store reserves [67 MiB for its memtables, and not
    139](../docs/STATIC_MEMORY.md#21-slabs-and-per-store-reservations).

From when a record arrives until it is committed, 99% / 99.9% / worst, in milliseconds. One run each,
with up to 32 records a transaction:

| records a second | `xf` | RocksDB |
|---|---|---|
| 1,000 (`slow-paced`) | 0.95 / 1.97 / 3.18 | 1.28 / 2.00 / 5.51 |
| 4,000 (`paced`) | 1.15 / 2.36 / 5.89 | 2.23 / 51.38 / 62.01 |

- **At 4,000 a second, one record in a thousand waits 22 times as long in RocksDB.** At 1,000 the two
  are level there.

### 24 stores at a fixed rate

1,000 records a second in each store, 24,000 in all, with 24 GiB of memory and `stagger`. One run each.
RocksDB has a database for each partition. The stores of `xf` share an `Env` with 768 MiB of cache
(`memory=96`; the default is 1,536). RocksDB has 2,048 MiB for its cache and memtables together:

| | `xf` | RocksDB, split |
|---|---|---|
| memory of the process at most, MiB | 2,876 | 3,233 |
| CPU seconds after filling, all threads | 197.3 | 266.4 |
| written for each byte received, settled | 4.62 | 5.81 |
| seconds to fill the stores | 605 | 305 |
| files at the end, MiB | 24,565 | 19,323 |
| from arrival to commit, 99% / 99.9% / worst, ms | 0.77 / 1.28 / 10.72 | 0.28 / 0.37 / 6.60 |

- **`xf` takes 357 MiB less memory than RocksDB, and 26% less CPU time after filling.** With the
  filling, it takes 7% more: 2,187.5 CPU seconds against 2,050.8. At `09c47fe` the same workload took
  5,880 MiB on the other machine. Part of the change is the smaller cache. On this machine, with
  its slower volume, `752be7c` took 4,023 MiB with a cache of 1,536 MiB, and 3,004 with 768.
- **RocksDB still has the shorter waits** at this rate, as it had at `09c47fe`.
- **24 stores need more than 1,024 open files.** A run with that limit stopped with error 24, too many
  open files.

### 24 stores at full speed

The same 24 stores, memory limit and `stagger`, but 1,000,000 records in each store, as fast as the
engine takes them, and 2 records a transaction. One run each, at `00b32c7`. Nothing else was busy on
the machine: other programs used 0.05 to 0.07 cores on average.

| | `xf`, cache of 768 MiB | `xf`, cache of 1,536 MiB | RocksDB, split |
|---|---|---|---|
| records a second | 129,411 | 124,128 | 309,207 |
| the same, with the rest | 129,411 | 124,128 | 203,700 |
| seconds for the rest | 0 | 0 | 40.2 |
| seconds to fill the stores | 606.4 | 607.1 | 296.5 |
| CPU seconds after filling, all threads | 885.0 | 842.7 | 921.6 |
| written for each byte received, with the rest | 4.57 | 4.57 | 2.76 |
| read / written after filling, MiB | 12,657 / 95,322 | 15,028 / 95,341 | 6,753 / 39,781 |
| both, MiB a second | 582 | 571 | 600 |
| files at the end, MiB | 26,600 | 26,600 | 19,874 |
| memory of the process at most, MiB | 3,149 | 4,293 | 3,235 |
| transactions, 99% / 99.9% / worst, ms | 11.0 / 29.4 / 259 | 11.3 / 26.7 / 268 | 3.3 / 8.7 / 161 |

- **RocksDB is faster here:** 2.39 times as many records a second while the clock runs, and 1.57 times
  with the 40 seconds that it then needs to finish its compaction. `xf` has nothing left to finish.
- **The disk is probably the limit for both, and not the CPU.** They moved 571 to 600 MiB/s, and the
  volume is reportedly configured for 600. `xf` used about 5 of the 16 cores after filling. For each record it moved 4.6
  KiB over the disk, and RocksDB 2.0 before it caught up. So to be faster here, `xf` has to write
  less. That is [the direction for 0.0.3](../docs/DESIGN.md#speed).
- **RocksDB writes less in this run than at a fixed rate:** 2.76 bytes settled for each byte received
  (1.91 in the 78-second steady phase plus 40 seconds of deferred compaction), against 5.81 above.
  This run is short. A longer one may favour `xf`. That is *not
  measured*.
- **With 768 MiB of cache, `xf` takes 86 MiB less memory than RocksDB, and 4% less CPU time after
  filling.** With the filling, it takes 8% more CPU time, or 4% more if the 106 CPU seconds that
  RocksDB needs for the rest count too.
- **A larger cache did not help.** With 1,536 MiB, `xf` did 4% fewer records a second and took 1,144
  MiB more.
- **`xf` was not faster than at `752be7c`.** That commit did 134,994 records a second in one earlier
  run, which has no line in `summary.tsv`. `00b32c7` did 4% fewer, wrote 8% more, and took 21% less CPU
  time with the filling. 4% may be noise.

### Memory that 0.0.2 gives back

`e0ee6e1` changed two things after the runs above. Neither changes a stored byte. Both are
*measured* in the [small soak](../trial/soak/README.md#the-small-soak):

- **The first and last key of an open table lie in the same buffer as its index and filter.** Before,
  each had a small allocation of its own, which kept a slab of 16 KiB in Blood's allocator from being
  used again. At the end of the soak those slabs held 720 KiB, down from 15,776.
- **By default, an `Env` gives slabs back after a burst of snapshots.** Unless `prefault` is enabled,
  it keeps only the free slabs that the stores' own memtables can still need. Before, it kept as much as the whole budget for snapshots.
  The heap in use of an old process was 9% larger than that of a new one with the same data. It is
  now 1% smaller.

### Calls in memory

`trial cost` on the same machine, with one thread. Medians of 6 runs, in which the three builds took
turns, in nanoseconds a call:

| call | `752be7c` | `4b6e164` | `2ff750b` |
|---|---|---|---|
| `scan`, 20,000 pairs | 779,000 | 1,278,000 | 600,000 |
| `table`, a `get` from a cached block | 665 | 649 | 635 |
| `memtable`, a `get` from the memtable | 377 | 374 | 362 |
| `reader-table`, `Reader.get` from a cached block | | 636 | 614 |
| `fresh-table`, the same with a snapshot for each call | | 845 | 827 |
| `reader-memtable`, `Reader.get` from the memtable | | 353 | 355 |
| `fresh-memtable`, the same with a snapshot for each call | | 533 | 533 |
| `apply`, a record with 4 writes | 2,235 | 2,095 | 1,888 |

- **Scans had become slower, and are now faster than before.** `5dc6a4b` added two files, and the
  compiler then stopped copying 17 small functions into the loop of a scan. `2ff750b` makes it copy
  them. A scan takes 53% less time than at `4b6e164`, and 23% less than at `752be7c`. **Of the 0.0.2
  runs above, only those of 24 stores at full speed (`00b32c7`) have that change, and those of
  `4b6e164` do not.** `a91f37b` has it too.
- **`Reader.get` saves 26% for a cached block and 33% for the memtable** at `2ff750b`, because it takes
  no snapshot.
- **`apply` takes 16% less time than at `752be7c`, but the runs overlap.** The six of `2ff750b` took from
  1,843 to 2,127 ns, and those of `752be7c` from 2,041 to 2,368.

### What is still to be measured

- **Everything on NVMe** at `4b6e164` or later.
- **0.0.2 itself.** The runs above are of the two commits named, and not of the release.
- **24 stores at full speed for longer,** until RocksDB no longer puts off compaction.
- **The [ledger](README.md#every-commit-that-could-change-the-speed).** It needs `perf`, which this
  machine does not permit.

Other programs also ran during the runs of `4b6e164`. They used at most 25 MiB/s of the disk and 2.7
cores on average. A run with more than 40 MiB/s or 4 cores was repeated. The first runs of 24 stores
at full speed had too much company, so those above are from later, at `00b32c7`.

In every pair both engines read the same and ended with the same contents.
[`summary.tsv`](summary.tsv) has the lines, under `4b6e164/devbox-ebs`, `00b32c7/devbox-ebs` and
`752be7c/devbox-ebs`. The runs on the slower volume have none. What the runs printed is not on
`bench-results` yet.

## Both engines at 0.0.1

`xf` at `09c47fe`, with a helper thread, beside RocksDB 11.14.0 with the settings of Restate: LZ4, and Zstd for the deepest level. The workload is [described
below](#what-was-compared). One run for each figure, with both disks in use at the same time. In all
10 pairs of runs, both engines read the same and ended with the same contents. The output is in
[`compare/results/09c47fe`][09c47fe].

Blood 0.0.22 compiled `xf` for these runs. Releases 0.0.1 and 0.0.2 use 0.0.23, which needs 1.9% more
instructions a record on one thread, and took 3.5% longer on a store that fits in memory.
[TOOLCHAIN.md](../docs/TOOLCHAIN.md#blessed-tools) says why. They also have a [memtable in
slabs](../docs/DESIGN.md#concurrent-readers), which needs less memory and time for each write, and
[faster scans from disk](#scans-from-disk). We have not repeated the runs below with any of these.

### Throughput

Records a second over 8,000,000 records, 2 a transaction, and by part of the run:

| | NVMe, `xf` | NVMe, RocksDB | EBS, `xf` | EBS, RocksDB |
|---|---|---|---|---|
| **all** | 20,000 | 18,200 | 11,300 | 9,100 |
| the first 1,000,000 | 20,900 | 18,700 | 11,800 | 10,200 |
| the third | 19,900 | 17,800 | 11,500 | 8,700 |
| the fifth | 19,100 | 18,100 | 10,600 | 9,000 |
| the eighth | 20,200 | 18,200 | 10,900 | 9,000 |
| **all, values that do not compress** | 15,400 | 13,700 | 6,100 | 5,100 |

- **`xf` no longer slows down as it runs.** The last million is 3% slower than the first on NVMe,
  and 8% on EBS. For RocksDB it is 3 and 12%.
- **Both engines were faster on another machine of the same type:** 21,600 and 20,800 on NVMe for
  `xf` at `55f17e2` and the same RocksDB. Compare engines within a table, and not across them.

### What it costs

For the same runs with values that compress, after filling:

| | NVMe, `xf` | NVMe, RocksDB | EBS, `xf` | EBS, RocksDB |
|---|---|---|---|---|
| CPU seconds, all threads | 492 | 714 | 533 | 771 |
| written for each byte received | 4.3 | 5.8 | 4.3 | 6.4 |
| read from the disk | 14 GiB | 43 GiB | 14 GiB | 41 GiB |
| files, on average and at most | 1.1, 1.2 GiB | 1.3, 1.7 GiB | 1.1, 1.2 GiB | 1.1, 1.6 GiB |
| memory of the process, at most | 307 MiB | 282 MiB | 308 MiB | 264 MiB |

Seconds of that by what the partition's thread was doing:

| | scans | gets | commits |
|---|---|---|---|
| NVMe, `xf` | 166 | 71 | 141 |
| NVMe, RocksDB | 209 | 137 | 60 |
| EBS, `xf` | 398 | 132 | 158 |
| EBS, RocksDB | 466 | 314 | 66 |

- **`xf` reads faster and commits more slowly.** A commit in `xf` waits for its helper thread when
  the thread is behind. RocksDB lets its threads fall behind, within limits.
- **Filling the store** wrote 13.1 GiB in `xf` and about 10 in RocksDB, and took 151 and 135 CPU
  seconds on NVMe. `xf` must finish the compaction of each cycle on time, also when nobody reads.

### Waits

From when a record arrives until it is committed, 99% / 99.9% / worst, in milliseconds:

| | NVMe, `xf` | NVMe, RocksDB | EBS, `xf` | EBS, RocksDB |
|---|---|---|---|---|
| 1,000 records a second | 0.7 / 1.4 / 3.8 | 0.7 / 1.1 / 1.9 | 1.9 / 4.7 / 20 | 2.0 / 3.5 / 13 |
| 1,000, values that do not compress | 1.1 / 1.9 / 4.5 | 0.9 / 1.5 / 3.4 | 4.8 / 12 / 39 | 2.6 / 5.8 / 30 |
| 4,000 records a second | 0.9 / 2.0 / 14 | 1.2 / 2.2 / 6.3 | 5.4 / 134 / 164 | 36 / 64 / 84 |

[`waits.tsv`](waits.tsv) has more of each distribution, also for whole transactions and for filling.

- **On EBS at 4,000 a second, the longest waits of `xf` are at the start.** Its ten slowest
  transactions all ended in the first second after the store was filled, probably because the disk
  is still busy with that. Records queue up then. RocksDB's are spread over the run, so more of its
  records wait.
- **At full speed,** the slowest of 4,000,000 transactions took 6.9 ms in `xf` and 3.1 in RocksDB
  on NVMe, and 18 and 19 on EBS. While the store was filled it was at most 45 ms.

### Shorter runs

These are from `55f17e2`, one day earlier: 400,000 records on a store that was just filled, or
6,000,000. Records a second:

| | NVMe, `xf` | NVMe, RocksDB | EBS, `xf` | EBS, RocksDB |
|---|---|---|---|---|
| typical leader, 2 records a transaction | 23,100 | 25,100 | 12,100 | 14,000 |
| busy leader, 8 | 23,500 | 24,600 | 12,000 | 15,200 |
| follower, 128 | 23,500 | 25,500 | 12,200 | 14,300 |
| typical leader, values that do not compress | 18,200 | 17,500 | 6,100 | 6,700 |
| 6,000,000 records, 32 a transaction | 21,800 | 20,600 | 11,400 | 9,600 |

## Many partitions

24 partitions in one process, as on a Restate node, each with a thread, its own seed and 200,000
finished requests. They share 16 CPUs and 24 GiB of memory, Linux's cache of files included. RocksDB
ran in two layouts:

- **shared:** one database with a column family for each partition. That is Restate's default.
- **split:** a database for each partition, as with Restate's `use_multi_db_layout`, and as many
  background threads as in the shared one.

At full speed, 2 records a transaction, in thousands of records a second for all partitions. "With
the rest" also counts the time that an engine needs afterwards to finish its flushes and compaction:

| | `xf` | shared | split |
|---|---|---|---|
| NVMe, 48,000,000 records | 206 | 59 | 196 |
| the same, with the rest | 206 | 53 | 164 |
| EBS, 24,000,000 records | 91 | 57 | 164 |
| the same, with the rest | 91 | 48 | 136 |

What the runs on NVMe cost:

| | `xf` | shared | split |
|---|---|---|---|
| seconds to fill the stores | 292 | 696 | 285 |
| CPU seconds after that, all threads | 3,670 | 5,760 | 3,780 |
| memory of the process, at most | 6.2 GiB | 2.9 GiB | 3.1 GiB |
| files at the end | 26 GiB | 19 GiB | 20 GiB |

From when a record arrives until it is committed, 99% / 99.9% / worst, in milliseconds:

| records a second, in each partition | `xf` | shared | split |
|---|---|---|---|
| NVMe, 1,000 | 0.5 / 0.7 / 3.8 | 0.5 / 1.4 / 7.8 | 0.4 / 0.5 / 1.8 |
| NVMe, 4,000 | 0.6 / 1.5 / 11 | falls behind by 5 seconds | 4.6 / 10 / 35 |
| EBS, 1,000 | 1.1 / 2.1 / 15 | 0.5 / 1.3 / 7.3 | 0.4 / 0.5 / 8.1 |

- **`xf` and split databases are close at full speed on NVMe.** RocksDB leaves more work for later,
  so the longer both run, the more that favours `xf`.
- **On EBS split databases are 1.8 times as fast,** and 1.5 times with the rest counted. [That is
  mostly a lack of memory for files](#why-ebs-is-slower). Filling the stores took 687 seconds in
  `xf`, and 345 in split databases.
- **At 96,000 records a second in total, `xf` has the shortest waits.** At 24,000, split databases
  do.
- **`xf` takes twice the memory.** A store has up to two memtables and a cache of its own, where
  RocksDB has one limit for all. That memory is not there for Linux's cache of files.

All runs of one length read the same and ended with the same contents. The output is in the
directories `many-DISK` of [the same commit][09c47fe]. Runs of [three][55f17e2] [older][3c5a5b4]
[ones][f820499] of the same workload say more:

- **The 3 threads that Restate starts for split databases do not keep up at full speed.** With them,
  2 for flushes and 1 for compactions, RocksDB did 225,000 on NVMe. It then had 296 seconds of work
  left after 213, which makes 94,000. That is fine for bursts and not for a steady load. On a node
  with other databases there may be more threads.
- **With 8 partitions** `xf` did 147,000 on NVMe, the shared database 41,000 and split ones 137,000.
- **The helper thread hardly matters when CPUs are short.** Without it `xf` was 4% slower. With one
  partition it was 28 to 32%.
- **Partitions in step wait far longer.** At first all partitions ended their cycles in the same
  second, because each does the same work at the same pace. On EBS one record in a thousand then
  waited for 88 to 134 ms in `xf`, and for 4.5 in RocksDB. The tables above are from runs with
  `stagger`, which spreads them out. Nodes whose partitions get the same load after a restart could
  see it.

### Why EBS is slower

24 stores of `xf` have 26 GiB of files and take 6 GiB of memory, so with a limit of 24 GiB a third
of the files do not fit in Linux's cache. Split databases have 20 GiB and take 3, which just fits.
They still read from the disk, probably because files that are being replaced need room too. We ran
both again with 64 GiB, where everything fits, and once more with 24. Nothing else changed. At full
speed on EBS, in thousands of records a second:

| | `xf` | split | split, with the rest |
|---|---|---|---|
| 24 GiB | 91 and 93 | 164 and 178 | 136 and 138 |
| 64 GiB | 133 | 196 | 142 |

And what went over the disk each second after filling, in MiB, from the second set of runs:

| | `xf`, read | `xf`, written | split, read | split, written |
|---|---|---|---|---|
| 24 GiB | 96 | 344 | 82 | 392 |
| 64 GiB | 0 | 493 | 0 | 425 |

- **With enough memory the gap mostly closes.** `xf` gains 45% and split databases 10 to 20%. They
  are still 1.5 times as fast while the clock runs, but only 7% faster with the rest counted.
- **The limit is the volume's 500 MiB/s,** and not its 16,000 requests a second: `xf` made about
  3,400. Every byte that is read takes the place of one that could be written. With 64 GiB `xf`
  writes at that limit, 4.2 bytes for each byte received, so it cannot be faster on this volume
  without writing less.
- **The rest of the gap is work that RocksDB puts off.** With 64 GiB it had written 2.5 bytes for
  each byte received when the clock stopped, and 3.5 after it caught up. With one partition it
  settles at 6.4, so longer runs may favour `xf`. That is *not measured* with 24.
- **Smaller files or less memory would help here,** and hardly on NVMe, where reads are cheap.

### What the memory is

One store on another machine, with the allocator's own counters turned on. The process had 249 MB
of memory in use near the end of its run, without the program's own code:

| | MB |
|---|---|
| the cache, whose limit is 67 MB | 83 |
| pieces of up to 14 KiB, by their sizes mostly entries of memtables | 58 |
| larger pieces: indexes and filters, buffers, and 7 MB of the driver's | 47 |
| memory that nobody uses, but that the allocator still holds | 61 |

- **A quarter is held by the allocator,** jemalloc, which RocksDB brings along. Most of it is in
  pages that are partly in use.
- **The cache takes 23% more than its limit.** Its blocks are a little larger than 16 KiB, and
  jemalloc then gives each 20 KiB.
- **24 stores should be alike:** they took 6.2 GiB at most, which is 265 MiB each. That is an
  *estimate*, since we counted only one store.

### Why the shared database is slow

With 24 partitions, 88% of a transaction in the shared database is `commit`: 719 µs, and 37 with
split ones. All writes to a database go through one queue: the first writer in line writes for those
behind it, and the others wait. Thousands of records a second in smaller stores on NVMe:

| | with the indexes | without |
|---|---|---|
| shared, 8 partitions | 43 | 319 |
| shared, 24 | 61 | 71 |
| split, 24 | *not measured* | 456 |

- **Merge operands stop RocksDB from writing in parallel.** From its code: if any batch in a group
  has a merge, one thread inserts the whole group into the memtables. The indexes that we recorded
  keep their statistics with merges, so nearly every batch here has one.
- **With more partitions than CPUs, the queue is slow without merges too.** We did not find out why.
  It may be that a thread has to be woken for each turn.
- **What that means for Restate:** at 24 partitions it commits about 60,000 of these records a
  second in one database, whatever the disk. The indexes that we recorded are off by default, but
  any other merge in a batch has the same effect. With batches of up to 32 records, as Restate
  makes, it did 93,000 to 95,000, and fell behind the 96,000 that arrived.

## A store larger than memory

One partition with 2,000,000 finished requests, ten times as many as above, and 1 GiB of memory with
Linux's cache of files. `xf` is at `55f17e2` here, and at `f820499` for the
25,000,000 records. That is 8 to 9 GiB of files for `xf` and 7.2 to 8 for RocksDB. Records a
second, 2 a transaction:

| | NVMe, `xf` | NVMe, RocksDB | EBS, `xf` | EBS, RocksDB |
|---|---|---|---|---|
| 10,000,000 records, or 4,000,000 on EBS | 6,790 | 6,990 | 1,850 | 2,390 |
| 25,000,000 records | 6,920 | 7,150 | *not measured* | *not measured* |
| values that do not compress | 6,210 | 5,870 | 1,730 | 1,950 |

What the 25,000,000 records cost on NVMe, and the waits at 1,000 records a second:

| | `xf` | RocksDB |
|---|---|---|
| CPU seconds, all threads | 2,400 | 3,710 |
| written for each byte received | 5.6 | 10.0 |
| read from the disk | 324 GiB | 563 GiB |
| seconds to fill the store | 1,720 | 1,340 |
| 99% / 99.9% / worst, NVMe | 3.0 / 4.7 / 12 ms | 2.3 / 3.1 / 5.2 ms |
| the same, EBS | 45 / 84 / 133 ms | 15 / 28 / 50 ms |

- **On NVMe the engines are level,** and `xf` takes a third less CPU time and writes half as much.
- **On EBS `xf` is 22% slower, and 11% with values that do not compress.** The thread waits for
  reads there. A scan takes 1.1 ms in `xf` and 0.6 in RocksDB, whose filters let a scan skip tables.
  That is probably the reason, and item 2 of [the unfinished work](#unfinished-work).
- **At 1,000 records a second, `xf` waits three times as long on EBS.** It could do 1,850, so a
  burst takes a while to clear.
- **It should stay close to that.** To replace every request takes about 45,000,000 records. Over
  25,000,000 on NVMe `xf` became 8% slower and RocksDB 4% faster, so `xf` may lose a little more.

## What changed

Records a second for `xf` in the long runs, as they were measured along the way. Each had its own
build and driver settings, so take the steps as rough:

| | NVMe | EBS |
|---|---|---|
| `e363782`, the last comparison, 8,000,000 records | 9,300 | 2,800 |
| levels that follow the data, `4567f68`, 6,000,000 | 10,960 | 3,630 |
| the work of a cycle spread out, `8e5b59c`, 6,000,000 | 12,840 | 3,800 |
| a helper thread, 6,000,000 | 14,950 | 4,930 |
| compressed blocks and filters, 6,000,000 | 21,590 | 11,200 |
| all of it at `55f17e2`, 6,000,000 | 21,770 | 11,360 |

RocksDB did 21,500 and 9,700 in the last comparison, and about the same now, so the change is in
`xf`.

The sections from here on are the way there. Their figures for `xf` are those of the commit that
they name, and older than the ones above.

## What was compared

[`compare/README.md`](README.md) describes the work, the settings of RocksDB and their
limits. [A branch of its own][results] has the output of every run, and
[`summary.tsv`](summary.tsv) a line for each. In short:

- One partition, one request to Restate recorded once and played by many at a time, with reads that
  see the transaction's own writes. Each log record writes about 900 bytes.
- 200,000 finished requests are kept. A run ends with 0.8 GiB of files for RocksDB, and 1.5 to 1.6
  without compression. For `xf` it was 1.7 GiB, and is 1.0 since it compresses. Then 400,000
  records are measured, in which each request that finishes removes an old one.
- An `i7i.4xlarge` with ext4, on its local NVMe and on a gp3 volume with 16,000 IOPS and 500 MiB/s.
  Memory is limited to 1 GiB with Linux's page cache.
- In the sections below, `xf` at `dabb8a8` is "before", and at `e363782` "after". RocksDB's code and
  settings are the same in all runs.
- **Both engines read the same bytes in every pair of runs,** and ended with the same contents.

## The first comparison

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

RocksDB flushes and compacts in the background, and is not done when the clock stops. In these short
runs it needs 4 to 8 seconds more, to catch up and to flush its memtable. With that counted, it is
1.3 to 1.5 times as fast on NVMe, and 2.3 to 2.4 on EBS. In the longer runs below this hardly
counts: 10 seconds after 372 on NVMe, and 5 after 829 on EBS.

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
  it. Without compression RocksDB waits too: by the middle one of its runs, it took 58 seconds, and
  30 with it. That is half of the 54 seconds between the two engines, but [runs differ
  widely](#how-far-to-trust-this). Half of each value here compresses very well, and RocksDB still
  read 1.4 GiB from the disk with compression, so this may not carry over to `xf`.
- **Gets are no longer behind** those of RocksDB without compression, though `xf` had no filters.

### Longer runs

The runs above measure 30 seconds of `xf` on NVMe, and 85 on EBS. It takes about 5,000,000 records
to replace every request that is kept. Runs of 8,000,000, with 2 records a transaction, counting
only seconds that belong wholly to the measured part:

| records | NVMe, `xf` | NVMe, RocksDB | EBS, `xf` | EBS, RocksDB | files, `xf` |
|---|---|---|---|---|---|
| the first 1,000,000 | 12,500 | 23,000 | 4,430 | 11,300 | 1,740 MiB |
| the third | 9,600 | 21,500 | 2,930 | 9,600 | 2,160 MiB |
| the fifth | 8,800 | 21,100 | 2,610 | 9,600 | 2,490 MiB |
| the seventh | 8,400 | 21,100 | 2,440 | 9,500 | 2,540 MiB |

All columns but the last are records a second. Both engines ended with the same contents on both
disks.

- **The data did not grow.** The store holds 8.15 million pairs after 400,000 records, and 8.19
  million after 8,000,000: about 1.6 GiB by the sizes in the script.
- **What grows is what was deleted.** Level 2 may hold 1 GiB before anything has to move to level 3,
  where deletions take effect, and all data together is 1.6 GiB. In a run in memory on another
  machine, about half of the entries in level 2 became deletions, and it stayed near 880 MiB, below
  its limit, so level 3 kept what they hide. Also, of the tables that could move,
  `engine/plan.blood` takes the cheapest to merge, whatever they delete. RocksDB sizes its levels
  from the deepest one up, and compacts tables with many deletions early.
- **Reads pay for it.** `xf` reads 6 kB from the disk for each record at first, and 12 in the end.
  RocksDB reads 4.5, and then 5.5 to 6.
- **RocksDB's files swing** between 0.8 and 1.7 GiB while it runs, 1.1 to 1.3 on average, and are
  back at 0.8 after it has caught up.

Microseconds for each record, over all 8,000,000:

| | scans | gets | commits |
|---|---|---|---|
| NVMe, `xf` | 36 | 34 | 34 |
| NVMe, RocksDB | 22 | 14 | 6 |
| EBS, `xf` | 163 | 123 | 65 |
| EBS, RocksDB | 55 | 37 | 7 |

### Levels that follow the data

Since `4567f68`, a level holds no more than its share of the deepest one that has tables, so level 2
no longer fills up with deletions. Runs of 6,000,000 records with 2 a transaction, before it (at
`d4ce4f4`) and after, in records a second:

| records | NVMe, before | NVMe, after | EBS, before | EBS, after |
|---|---|---|---|---|
| the first 1,000,000 | 12,320 | 11,290 | 4,480 | 3,970 |
| the third | 9,740 | 11,100 | 3,070 | 3,650 |
| the sixth | 8,490 | 11,290 | 2,540 | 3,770 |
| all | 9,660 | 10,960 | 3,040 | 3,630 |

- **The files stay between 1.7 and 2.0 GiB.** The run ends with 1,901 MiB of them, and ended with
  2,591 before.
- **It costs 8 to 11% of the speed of a young store,** and 2% more bytes written. The 99% of `apply`
  rose from 0.25 to 0.30 ms on NVMe, and from 1.02 to 1.15 ms on EBS.
- **Spreading out the work of a cycle made it faster too.** `8e5b59c` did 12,840 records a second on
  NVMe and 3,800 on EBS over the same 6,000,000, one run each, with 32 records a transaction. The
  slowest transaction took 19 ms on NVMe, and 55 on EBS.
- **All runs ended with the same contents.** NVMe has the mean of two runs each way, and EBS one.
  The two disks were measured at the same time, and RocksDB did not run again.

## Pauses

At 1,000 records a second, from when a record arrives until it is committed, in milliseconds:

| 99% / 99.9% / worst | `xf` at first | `xf` before `8e5b59c` | `xf` at `8e5b59c` | RocksDB |
|---|---|---|---|---|
| NVMe | 36 / 210 / 244 | 4.3 / 44 / 75 | 1.2 / 2.4 / 6.9 | 0.6 / 1.3 / 2.0 |
| EBS | 96 / 260 / 302 | 21 / 82 / 109 | 11 / 38 / 74 | 2.4 / 5.5 / 24 |

At 4,000 a second, which on EBS is close to the most that `xf` can do:

| half within / 99% / 99.9% / worst | `xf` at `e363782` | `xf` at `8e5b59c` | RocksDB |
|---|---|---|---|
| NVMe | 0.08 / 29 / 65 / 74 | 0.08 / 3.0 / 12 / 20 | 0.07 / 1.0 / 1.8 / 6.3 |
| EBS | 78 / 1,007 / 1,102 / 1,102 | 436 / 1,577 / 1,611 / 1,624 | 0.07 / 62 / 193 / 205 |

One run each, with the output in [`compare/results/8e5b59c`][8e5b59c]. RocksDB did
not run again.

- **The long pauses were the ends of cycles.** One comes after every 32 MiB of writes. The record
  that ended a cycle took 59 ms on NVMe and 78 on EBS, to copy the memtable out and to build and
  sync its tables, and `publish` added 11 and 24. That work is now spread over the records after it:
  see [what ordinary records wait for](../docs/DESIGN.md#pauses). The end of a cycle takes 1.7 and
  6.9 ms.
- **What is left on EBS is waiting for syncs.** `publish` takes 19 ms there and 3.3 on NVMe, and a
  piece of a table up to 10. `apply` waits for each of them, because it has only one thread.
- **Close to its limit, `xf` queues.** On EBS no transaction took more than 54 ms at 4,000 records a
  second, but records waited for up to 1.6 seconds. `xf` can do 4,370 a second there while nothing
  waits, so a queue drains slowly. That is a lack of speed, not a pause. It is no better than at
  `e363782`, but EBS varies too much to say that it is worse.
- **This workload has no checkpoint records.** [DESIGN.md](../docs/DESIGN.md#pauses) has their
  times.

### With a helper thread

Since `7b38bdd` another thread can make the tables: see
[DESIGN.md](../docs/DESIGN.md#lending-the-work-out). Transactions of 32 records, one run each, with
the output in [`compare/results/7b38bdd`][7b38bdd]:

| records a second, in the engine | without | with |
|---|---|---|
| NVMe | 13,610 | 17,460 |
| EBS | 4,430 | 5,850 |

From when a record arrives until it is committed, in milliseconds. The runs without are those above:

| half within / 99% / 99.9% / worst | without | with |
|---|---|---|
| NVMe, 1,000 a second | 0.07 / 1.2 / 2.4 / 6.9 | 0.07 / 1.2 / 2.0 / 5.1 |
| EBS, 1,000 a second | 0.08 / 11 / 38 / 74 | 0.12 / 6.6 / 27 / 44 |
| NVMe, 4,000 a second | 0.08 / 3.0 / 12 / 20 | 0.07 / 2.0 / 10 / 19 |
| EBS, 4,000 a second | 436 / 1,577 / 1,611 / 1,624 | 1.6 / 470 / 553 / 553 |

- **It is 28% faster on NVMe and 32% on EBS,** for the same CPU time and the same contents.
- **`publish` still synced on the thread that applies records,** for 18 to 19 ms on EBS. That is most
  of what is left of the slowest records there. The helper has since taken that over too. On the
  development machine, which has an EBS disk and other work to do, the slowest transaction at 1,000
  records a second then took 3.0 and 2.3 ms in two runs. In the runs before, it took 11 and 22 ms.
- **While the store was filled, a transaction took up to 0.6 seconds on NVMe and 2.4 on EBS,** and
  one took 0.28 seconds on EBS after that. The thread was behind, and one record waited for all that
  was left. That waiting has since been spread over many records, as the next section shows.

### With the waiting spread out

When the helper falls behind, each record now waits for a part of what is left, and not one record
for all of it. The helper publishes roots too. Before is the engine with a helper, compression and
filters, and after is `3afcea8`. Both ran on one machine, with both disks measured at the same time.
The output is in [`compare/results/3afcea8`][3afcea8], in the files that end in `before` and
`publish`. All runs of one length ended with the same contents.

At full speed, in transactions of 32 records. The short runs are the mean of three. Of the long
ones there is one before and three after:

| before / after | NVMe | EBS |
|---|---|---|
| records a second, right after filling | 19,140 / 18,890 | 11,830 / 11,300 |
| the same, over 6,000,000 records | 18,620 / 18,640 | 10,260 / 10,610 |
| 99% of the transactions, 6,000,000 records | 4.1 / 5.6 ms | 9.2 / 11.8 ms |
| 99.9% | 11.5 / 8.4 ms | 28 / 16 ms |
| slowest transaction | 751 / 13 to 15 ms | 1,133 / 36 to 39 ms |
| seconds with one above 200 ms | 147 of 324 / none | 141 of 586 / none |

At a set rate, for 60 seconds that start right after the store was filled at full speed. Two runs
each at 1,000 a second, and one at 4,000:

| before / after | NVMe, 1,000 | NVMe, 4,000 | EBS, 1,000 | EBS, 4,000 |
|---|---|---|---|---|
| slowest transaction after the first 10 seconds | 2.4, 3.5 / 2.6, 2.8 ms | 6.1 / 4.7 ms | 19, 18 / 9.1, 6.6 ms | 19 / 6.9 ms |
| 99.9% of the records, all 60 seconds | 1.1, 1.5 / 2.1, 2.1 ms | 5.0 / 4.3 ms | 6.0, 5.1 / 13, 11 ms | 21 / 206 ms |

- **The long pauses at full speed are gone,** and over 6,000,000 records that costs no speed. Right
  after filling it costs 1% on NVMe and 4% on EBS.
- **Publishing no longer shows.** On EBS, every cycle had one transaction of 17 to 19 ms before.
- **After a burst, the first seconds are slower.** The store is behind when the filling ends. Before,
  one record paid for that at once, with 91 to 629 ms on EBS, and it counted as the last of the
  filling. Now it is spread over the first second or two. At 4,000 records a second on EBS, records
  then queued for up to 0.22 seconds.

## Bytes written

For each byte received:

| | `xf` | RocksDB | RocksDB, not compressed |
|---|---|---|---|
| filling the store and 400,000 records | 6.0 | 2.8 | 5.0 |
| 8,000,000 records after filling | 7.1 | 5.7 on NVMe, 6.3 on EBS | *not measured* |

So `xf` writes twice as much while a store is filled, but only 13 to 24% more once it runs. RocksDB
also merges two memtables into each flush, and two flushes at a time into level 1.

## Compression and filters

Blocks are now compressed, and tables have filters: see
[DESIGN.md](../docs/DESIGN.md#tables-and-blocks). With a helper thread on the benchmark machine,
over 400,000 records after filling, in transactions of 32, one run each:

| before / after | NVMe | EBS |
|---|---|---|
| records a second, in the engine | 17,460 / 23,510 | 5,850 / 12,980 |
| written | 2,583 / 1,553 MiB | 2,600 / 1,556 MiB |
| read from the disk | 2,298 / 511 MiB | 2,240 / 507 MiB |
| files at the end | 1,789 / 1,051 MiB | 1,789 / 1,051 MiB |
| CPU time, all threads | 19.5 / 21.2 s | 23.2 / 22.6 s |
| mean of a `get` that finds nothing | 20 / 2.5 µs | 40 / 3.2 µs |
| mean of a scan | 102 / 49 µs | 402 / 127 µs |

At 1,000 records a second, from when a record arrives until it is committed, in milliseconds:

| 99% / 99.9% / worst | before | after |
|---|---|---|
| NVMe | 1.2 / 2.0 / 5.1 | 0.5 / 0.8 / 3.4 |
| EBS | 6.6 / 27 / 44 | 2.3 / 5.0 / 27 |

Over 6,000,000 records after filling, one run each, with both disks measured at the same time:

| before / after | NVMe | EBS |
|---|---|---|
| records a second, in the engine | 14,950 / 21,590 | 4,930 / 11,200 |
| the first 1,000,000 | 15,600 / 22,200 | 5,590 / 12,050 |
| the sixth | 14,700 / 20,400 | 4,740 / 10,420 |
| written for each byte received | 7.3 / 4.4 | 7.3 / 4.4 |
| read from the disk | 46,500 / 12,230 MiB | 45,950 / 12,300 MiB |
| files at the end | 1,995 / 1,133 MiB | 1,955 / 1,133 MiB |
| CPU time, all threads | 320 / 339 s | 381 / 358 s |
| slowest transaction | 24 / 680 ms | 218 / 989 ms |

- **The gain lasts.** It is 44% on NVMe and 127% on EBS, and all four runs ended with the same
  contents.
- **Most of the gain is in reads.** The store has 1 GiB of memory, Linux's cache of files included,
  and is now no larger than that. So the gain should be smaller for a store that is far larger than
  memory, and [it is](#a-store-larger-than-memory).
- **At full speed the helper now falls behind more,** since the store asks for more. One record then
  waited for up to 0.7 seconds on NVMe and 1.0 on EBS, and in the long runs more than 0.2 seconds in
  139 of the 282 seconds on NVMe. That waiting has since been
  [spread out](#with-the-waiting-spread-out).
- **Filling a store takes a third more CPU time,** 134 seconds and not 100, to compress what is
  soon compacted again.

The output is in [`compare/results/XFT3`][XFT3], and that of the runs before in
[`compare/results/7b38bdd`][7b38bdd]. To tell the two changes apart, 300,000 records
ran in memory on the development machine, the mean of two runs each:

| | before | compressed | and with filters |
|---|---|---|---|
| records a second, in the engine | 44,900 | 36,400 | 37,400 |
| the same, with a helper thread | 60,400 | *not measured* | 51,700 |
| written | 2,304 MiB | 1,338 MiB | 1,355 MiB |
| files at the end | 293 MiB | 166 MiB | 168 MiB |
| CPU time | 12.7 s | 15.7 s | 15.3 s |
| mean of a `get` that finds nothing | 5.0 µs | 5.4 µs | 1.3 µs |

- **`xf` writes 40% less.** Half of each value here compresses very well, so other data may gain
  less. In memory, where writing is free, only the CPU time that it costs shows.
- **Decompressing each new block to compare it** came after these runs, and costs another 2%.
- **Filters answer most lookups of absent keys.** The rest of a lookup, such as the search in the
  memtables, stays.

### With files kept open

A store now keeps up to 64 table files open between reads. Before, a compaction opened its input
again for each block. The runs without are those of
[the last comparison](#with-the-waiting-spread-out), and those with it end in `files64`. Each figure
is the mean of three runs:

| without / with | NVMe | EBS |
|---|---|---|
| records a second, right after filling | 18,890 / 19,250 | 11,300 / 11,560 |
| the same, over 6,000,000 records | 18,640 / 19,160 | 10,610 / 11,390 |
| read from the disk, 6,000,000 records | 11,400 / 10,230 MiB | 11,450 / 10,200 MiB |

- **It gains 3% on NVMe and 7% on EBS over 6,000,000 records,** and 2% right after filling. On EBS
  the slowest run with it was faster than the fastest without.
- **It reads a tenth less from the disk.** That explains why EBS gains more. Why it reads less is
  *not measured*.

### What EBS still costs

The mean transaction of the long runs after compression, in microseconds. It has 32 records:

| | NVMe | EBS |
|---|---|---|
| all of it | 1,480 | 2,860 |
| scans | 560 | 1,550 |
| lookups | 260 | 550 |
| `commit`, with the waiting for the helper | 610 | 700 |
| of that, `publish` | 2.6 | 16 |

- **Reads are 93% of the difference,** and three quarters of that is scans. A scan reads one block
  after another, from each level in turn.
- **Several syncs at once would gain at most about 12% on EBS.** That is *estimated*: a record's
  `apply` takes 21 µs and not 10 on average because of the waiting for the helper, and syncs are only
  a part of what the helper does. At a pace that the store keeps up with, nothing waits for it.

## Scans from disk

*Measured* on the devbox, on an EBS volume, with a store of 2 GB. A scan reads one block of every
level, and [read them one after another](#what-ebs-still-costs). Now it first asks the disk for the
next two blocks of each level, and then reads them. The whole workload, with 1 GiB of memory for the
process and the system's cache of files, as the middle one of three pairs of runs:

| | before | after |
|---|---|---|
| records a second | 7,073 | 8,858 |
| mean of a scan | 281 µs | 194 µs |
| 99% of scans | 1,901 µs | 754 µs |
| mean of a `get` that finds a value | 28.9 µs | 28.6 µs |
| mean of a `commit` | 59.5 µs | 59.2 µs |
| 99.9% of commits | 819 µs | 950 µs |
| read from the disk | 9,489 MiB | 9,028 MiB |

All runs ended with the same contents. The three runs of each differed by less than 1%, except for
the slowest commits.

`xf-compare reads` times only the reads of finished requests, eight scans and four lookups each, with
512 MiB and a cold cache. The middle one of four runs, in microseconds for each request:

| | from disk | in memory |
|---|---|---|
| before | 4,793 | 123 |
| two blocks of each level at once | 3,536 | 122 |
| the same, and all scans of a record at once (`Scan.expect`) | 2,562 | |
| filters of key prefixes, nothing asked for ahead | 3,469 | 87 |
| both filters and two blocks at once | 3,288 | 89 |

- **One block of each level gives most of it:** 4,074 µs, against 3,941 for two and 3,937 for eight,
  in an earlier series where the old way took 5,279.
- **In memory it costs nothing.** Asking takes 2 to 5% of a scan's time. Copying only the part of a
  block that is in the range, and one lock for all levels, save as much.
- **Filters of prefixes were tried and left out.** From disk they gain 7% on top of asking ahead,
  which is not worth a new format. And the length must suit the keys: these have the first 26 bytes
  of each, which is what the scans of this workload have in common. With 10 bytes, a request takes
  3,945 µs from disk. Files grow by 0.4%, memory by 12 MiB at most, and filling takes 6% more CPU
  time. In memory, scans take a third less time.
- *Not measured:* `F_RDADVISE`, the call that macOS has for this.

The same on an i7i.4xlarge, both with the memtable from before the one in slabs. The mean of two
pairs of runs, which differed by up to 3%:

| | NVMe, before | after | EBS, before | after |
|---|---|---|---|---|
| records a second | 15,723 | 16,669 | 5,031 | 6,153 |
| mean of a scan | 102 µs | 83 µs | 390 µs | 275 µs |
| 99% of scans | 737 µs | 467 µs | 2,687 µs | 1,163 µs |
| mean of a `get` that finds a value | 10.8 µs | 11.8 µs | 39.7 µs | 40.1 µs |
| 99.9% of commits | 2,359 µs | 2,884 µs | 942 µs | 1,000 µs |
| 99.9% of transactions | 3,834 µs | 3,637 µs | 11,665 µs | 9,306 µs |
| memory at most | 333 MiB | 330 MiB | 327 MiB | 329 MiB |

- **Two blocks are better than one on EBS.** With one, it does 5,918 records a second, and 99% of
  scans take at most 1,802 µs. The slowest commits are the same: 942 µs for 99.9% of them.
- **On NVMe the slowest commits take longer,** by a fifth. Transactions as a whole do not.
- **`Scan.expect` gives the most.** A request from a cold cache takes 1,286 µs on NVMe, 1,083 with
  two blocks at once, and 732 with all its scans at once too. On EBS it is 6,600, 4,952 and 2,890.

With the memtable in slabs as well, as in 0.0.1, it does 17,755 records a second on NVMe and 6,967
on EBS, with at most 262 MiB of memory. 99.9% of commits then take at most 3,178 µs and 1,278 µs.

## Exports

From the trials of exports, on an EBS volume that others were using. They store what this comparison
writes, but with another merge operator and without its reads. [DESIGN.md](../docs/DESIGN.md#sizing)
has the details:

- **A new process imports a root, replays the rest of the log and ends in the same root hash,** for
  two workloads of 4 and 5 GiB of writes.
- **Later exports copy only what changed.** For what Restate does, that is 262 MiB (the median) for
  each 64 MiB of new writes, with a store of 1.7 GiB: 17% of a root on average. Below about 150 to
  200 MiB, an export shares nothing with the one before.
- **Importing 0.9 GiB took 12 to 18 seconds,** because it copies the whole store before it opens.
- **It survives crashes.** In 180 lives of a store with 68 kills on LazyFS, all 893 exports that
  were reported as done survived.
- **Unfinished:** an interrupted export or import starts over, damage inside a file of an export
  shows only on import, and one machine at a time can export to a directory.
  [FAULTS.md](../docs/FAULTS.md#exports) has the remaining gaps in crash safety.

## What the design costs

**Because stores must be equal at every root:**

- **What decides the contents of a table is part of the protocol:** operators, settings, what to
  compact, and later a compression library. A change to any of them needs a new version, and all
  replicas have to switch at the same record.
- **Tables are named by their contents,** so every one is hashed: about 14% of the CPU samples of a
  [profile][] on NVMe. That meets the condition under which
  [DESIGN.md](../docs/DESIGN.md#alternatives-considered) wanted to reconsider it. It is also what
  makes roots comparable and exports share tables, so our advice is to keep it, and to make it
  cheaper.

**Because of the protocol that we chose,** which could change without giving up equal stores:

- **A cycle's compaction must be done by the cycle's end.** RocksDB can fall behind in a burst and
  catch up later. `xf` owes at most one cycle's work, but it pays on time, whatever else the machine
  is doing. That bounds the work, not how long a record waits.
- **A checkpoint right after another cannot be prepared for,** because there was no time to work
  ahead. How much it must do depends on what the last cycle left, up to a whole cycle's work.

## Unfinished work

The gains are *estimates*.

1. **Compact tables with many deletions first,** as RocksDB does (question 3 in
   [DESIGN.md](../docs/DESIGN.md#open-questions)). It may help less now that levels follow the data.
   It needs runs of at least 5,000,000 records to judge.
2. **Read less.** A finished request is removed after scans of its journal, a quarter of which never
   find anything, where RocksDB has filters. The filters of `xf` are of whole keys, so scans cannot
   use them yet. `Memtable.find` also combined all versions of a key, which `d4ce4f4` fixed after
   these runs.
3. **Fill a store faster,** the largest gap that is left. Compressing takes a third more CPU time
   there, much of it for tables that are soon compacted again. The levels near the top could stay
   uncompressed.
4. **Compact and build tables on another thread.** A caller now can:
   [DESIGN.md](../docs/DESIGN.md#lending-the-work-out) says how, and [above](#with-a-helper-thread)
   is what it gains. With [24 partitions on 16 CPUs](#many-partitions) that is only 4%.
5. **Have several syncs under way at once.** It would gain little now, and it changes how a failed
   write is noticed: see [below](#what-ebs-still-costs).

**Looked at and put off:**

- **A faster BLAKE3.** Blood's is not scalar: it uses AVX2, and hashes 3.1 GB/s in pieces of the size
  of our blocks. The BLAKE3 crate for Rust does 3.9 with AVX2 and 8.4 with AVX-512, on the same
  machine.

**Tried and left out: reading ahead for compaction.** With `trial measure` and 2 GiB of records, the
mean of two runs took 5% less time on EBS (221 s, from 233) and 6% more on NVMe (80 s, from 76). The
99% of ordinary records rose from 1.6 to 2.4 ms on EBS, past the target of 2 ms, and the typical
checkpoint stayed at 50 and 30 ms. On this comparison's workload it changed nothing on NVMe: 10,700
records a second without it and 10,500 with it, over 3,000,000.

## How far to trust this

- **One run for most figures, and EBS varies widely.** We ran RocksDB three or four times on EBS:

  | records a second, lowest to highest | compressed | not compressed |
  |---|---|---|
  | 2 records a transaction | 9,985 to 15,483 | 6,015 to 8,821 |
  | 8 | 9,780 to 15,704 | 6,499 to 7,932 |
  | 128 | 12,228 to 13,801 | 6,751 to 8,266 |

  The tables above have the middle one, or one close to it. On NVMe two runs differed by up to 7%.
- **The machine was shared for part of the earlier runs on EBS.** Someone else ran short benchmarks
  between 21:46 and 22:40 UTC. They overlap the slowest compressed run with 2 records a transaction,
  and one without compression. The repeats had the machine to themselves and vary as much.
- **One recorded request.** The mix of requests, the payloads of 512 bytes to 1 KiB, and that half
  of each value compresses away are *estimates*. How much compression gains depends on them.
- **Not quite what Restate does by default.** It commits up to 32 records at a time, writes its
  position in the log once for each commit, and has the indexes that we recorded turned off. Here
  followers take 128, every record has its position, and the indexes are on: about 6% and 14% of the
  bytes. Both engines get the same.
- **24 partitions with the same load.** On a real node some are busy and others are not, and Restate
  runs other work on the same CPUs. No run
  was long enough to replace every request: that takes about 4,500,000 records in each partition,
  and these had 2,000,000 at most.
- **One run each for many partitions and the large store,** so differences of a few percent mean
  nothing there.
- **The preset of `xf` was never tuned,** and RocksDB has the defaults of Restate. Giving RocksDB as
  much memory as `xf` changed its throughput by less than 20%.

[results]: https://github.com/pcholakov/xf/tree/bench-results/compare/results
[55f17e2]: https://github.com/pcholakov/xf/tree/bench-results/compare/results/55f17e2
[8e5b59c]: https://github.com/pcholakov/xf/tree/bench-results/compare/results/8e5b59c
[7b38bdd]: https://github.com/pcholakov/xf/tree/bench-results/compare/results/7b38bdd
[3afcea8]: https://github.com/pcholakov/xf/tree/bench-results/compare/results/3afcea8
[09c47fe]: https://github.com/pcholakov/xf/tree/bench-results/compare/results/09c47fe
[3c5a5b4]: https://github.com/pcholakov/xf/tree/bench-results/compare/results/3c5a5b4
[f820499]: https://github.com/pcholakov/xf/tree/bench-results/compare/results/f820499
[XFT3]: https://github.com/pcholakov/xf/tree/bench-results/compare/results/XFT3
[profile]: https://github.com/pcholakov/xf/blob/bench-results/compare/results/e363782/long/profile.txt
