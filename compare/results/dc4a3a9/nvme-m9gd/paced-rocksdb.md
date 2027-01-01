filled
RocksDB, all phases: [("flushed bytes", 1113824862), ("compaction read bytes", 9887781332), ("compaction written bytes", 10279296642), ("write stall microseconds", 0), ("block cache hits", 4709719), ("block cache misses", 710119)]
rocksdb /nvme/scratch/bench/store retained=200000 records=400000 batch=32 rate=4000 timeline=/nvme/scratch/results/paced-rocksdb.csv

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 399617 | 31.6 | 8.1 | 69.6 | 335.9 | 434.2 | 606.2 | 1376.5 |
| begin | 399617 | 0.1 | 0.1 | 0.2 | 0.3 | 3.6 | 5.1 | 243.2 |
| `get` that finds a value | 573967 | 4.4 | 1.3 | 21.5 | 32.3 | 120.8 | 155.6 | 1157.6 |
| `get` that finds none | 82025 | 16.3 | 20.5 | 28.2 | 118.8 | 143.4 | 335.9 | 998.5 |
| scan of a prefix | 127988 | 41.2 | 28.7 | 100.4 | 143.4 | 245.8 | 335.9 | 1321.0 |
| buffer the writes of a record | 400000 | 2.0 | 1.1 | 4.1 | 8.4 | 10.0 | 22.5 | 388.8 |
| commit | 399617 | 6.6 | 4.0 | 14.6 | 22.0 | 31.7 | 124.9 | 779.7 |
| record, from arrival to commit | 400000 | 87.7 | 62.5 | 139.3 | 393.2 | 507.9 | 737.3 | 1485.0 |
| transaction of 128, while filling | 35944 | 1176.0 | 1146.9 | 1441.8 | 1835.0 | 2687.0 | 3538.9 | 3864.3 |

Slowest transactions, in milliseconds, and the second they ended at: 1.4 at 68.1, 1.4 at 80.4, 1.3 at 63.6, 1.0 at 37.7, 0.9 at 65.8, 0.9 at 2.2, 0.8 at 97.0, 0.8 at 95.8, 0.7 at 44.5, 0.7 at 29.2.

| | fill | steady |
|---|---|---|
| seconds | 47.6 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9730 MiB | 1135 MiB |
| written, as Linux sent to the disk | 9733 MiB | 1135 MiB |
| read from the disk | 1659 MiB | 758 MiB |
| CPU seconds, all threads | 103.4 | 21.3 |
| slowest transaction, milliseconds | 3.9 | 1.4 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 31667 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 3.27 |
| files at the end | 23, 828 MiB |
| memory at most | 228 MiB |
| calls of merge operators | 2800090 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 150.0 s |
| of that, counted by Linux as waiting for a disk | 1.8 s |
| CPU time, all threads | 126.6 s |
| `nvme0n1`: read, written | 2716, 10910 MiB |
| speed, both ways | 95 MB/s |
| requests | 993 a second, 94 KiB each |
| busy | 5% of the time |
| queue depth while busy | 2.0 |
