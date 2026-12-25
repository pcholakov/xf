RocksDB, all phases: [("flushed bytes", 1089195784), ("compaction read bytes", 10422111711), ("compaction written bytes", 10798010930), ("write stall microseconds", 0), ("block cache hits", 4432782), ("block cache misses", 687947)]
rocksdb /mnt/ebs/xf-v4/store partitions=1 retained=200000 timeline=final/ebs/paced-1000-rocksdb.csv batch=32 rate=1000 records=300000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 297520 | 102.8 | 15.9 | 124.9 | 1605.6 | 2555.9 | 4587.5 | 7830.2 |
| begin | 297520 | 0.6 | 0.4 | 1.2 | 2.2 | 6.4 | 18.4 | 748.7 |
| `get` that finds a value | 430450 | 13.9 | 2.6 | 27.6 | 65.5 | 1032.2 | 1474.6 | 5509.2 |
| `get` that finds none | 61566 | 69.1 | 25.1 | 54.3 | 983.0 | 1409.0 | 2555.9 | 4492.1 |
| scan of a prefix | 96024 | 160.7 | 51.2 | 802.8 | 1146.9 | 2228.2 | 4325.4 | 7377.4 |
| buffer the writes of a record | 300000 | 3.7 | 2.0 | 8.2 | 15.9 | 30.7 | 36.9 | 726.9 |
| commit | 297520 | 12.1 | 7.3 | 27.6 | 50.2 | 67.6 | 426.0 | 1409.1 |
| record, from arrival to commit | 300000 | 186.5 | 75.8 | 360.4 | 1998.8 | 3473.4 | 6946.8 | 13074.4 |
| transaction of 128, while filling | 35944 | 1570.4 | 1507.3 | 1835.0 | 3604.5 | 13107.2 | 23593.0 | 28362.8 |

Slowest transactions, in milliseconds, and the second they ended at: 7.8 at 285.1, 6.9 at 0.0, 6.7 at 14.8, 6.7 at 13.8, 6.7 at 0.0, 6.5 at 201.1, 6.1 at 187.0, 6.0 at 32.4, 5.9 at 187.6, 5.8 at 33.3.

| | fill | steady |
|---|---|---|
| seconds | 77.9 | 300.0 |
| received, keys and values | 3973 MiB | 261 MiB |
| written, as the program asked | 10292 MiB | 1015 MiB |
| written, as Linux sent to the disk | 10295 MiB | 1016 MiB |
| read from the disk | 2149 MiB | 932 MiB |
| CPU seconds, all threads | 135.7 | 27.0 |
| slowest transaction, milliseconds | 28.4 | 7.8 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 9811 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.3 |
| CPU seconds to settle | 0.3 |
| written for each byte received, settled | 4.01 |
| files at the end | 22, 816 MiB |
| memory at most | 274 MiB |
| calls of merge operators | 2728608 |
| read | 742528 found, 61566 missing, digest fe267ae81a8761cc |
| contents | 8151965 pairs, digest 7f8830936df0f116 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 383.4 s |
| of that, counted by Linux as waiting for a disk | 25.9 s |
| CPU time, all threads | 166.2 s |
| `nvme1n1`: read, written | 3293, 11381 MiB |
| speed, both ways | 40 MB/s |
| requests | 248 a second, 158 KiB each |
| busy | 17% of the time |
| queue depth while busy | 2.9 |
