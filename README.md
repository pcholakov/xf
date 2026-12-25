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

To add runs, commit them here and run `compare/summary.sh` on `main`.

[findings]: https://github.com/pcholakov/xf/blob/main/compare/FINDINGS.md
[xf]: https://github.com/pcholakov/xf
