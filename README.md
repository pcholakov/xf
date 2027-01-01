# What the runs printed

The raw output behind [`compare/FINDINGS.md`][findings] of [`xf`][xf], kept here so that a clone of
`main` stays small. This branch has no code and is never merged. `compare/summary.tsv` on `main` has
a line for each run.

`compare/results/COMMIT/` has the runs of `xf` at that commit of `main`. `XFT3` is the version of the
file format that first compressed its blocks. In a directory:

- `NAME.md` is what the driver and `trial/run.sh` printed. Its first line, or its second for RocksDB,
  has the settings.
- `NAME.csv` is what happened in each second, if the run kept that.
- `09c47fe` is the engine of 0.0.1. Its `one-DISK` has one partition. Its RocksDB
  runs, except those in `many-ebs`, are from the driver at `11ba787`, which has the same RocksDB,
  settings and workload.
- `09c47fe/cache-ebs` has 24 partitions with 64 GiB of memory, and once more with 24 GiB.
- `09c47fe/memory` has what jemalloc counted in `xf` with one partition, on another machine, and the
  patch that turns the counting on.
- `many-DISK` has 24 or 8 partitions in one process, and `large-DISK` a store of about ten times the
  memory.
- `compare/results/dc4a3a9/nvme-m9gd` has the AWS Graviton5 (`m9gd.2xlarge`, local NVMe ext4, Blood
  0.0.30) partition-replay runs beside RocksDB 11.14.0, the paired A–B–B–A `Config::staggered` runs
  and `stagger.patch` (`XF_STAGGER_OF=24`), per-second CSV timelines, and `trial cost` outputs.
- `kv-bench/aed53f6` has the four-engine `kv-bench --scale full` results (`full-1798810166.{md,tsv}`)
  and methodology (`README.md`) comparing `xf` beside RocksDB 11.8.1, fjall 3.1.13, and LMDB
  (`heed` 0.23.1) on the same `m9gd.2xlarge` NVMe host.

To add runs, commit them here and run `compare/summary.sh` on `main`.

[findings]: https://github.com/pcholakov/xf/blob/main/compare/FINDINGS.md
[xf]: https://github.com/pcholakov/xf
