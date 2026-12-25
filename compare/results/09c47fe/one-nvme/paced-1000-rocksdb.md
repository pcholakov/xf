RocksDB, all phases: [("flushed bytes", 1089187099), ("compaction read bytes", 9886354570), ("compaction written bytes", 10319846397), ("write stall microseconds", 0), ("block cache hits", 4493347), ("block cache misses", 669049)]
rocksdb /mnt/nvme/xf-v4/store partitions=1 retained=200000 timeline=final/nvme/paced-1000-rocksdb.csv batch=32 rate=1000 records=300000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 300000 | 73.9 | 33.8 | 151.6 | 639.0 | 999.4 | 1376.3 | 1812.9 |
| begin | 300000 | 1.8 | 2.3 | 2.4 | 3.3 | 9.0 | 10.2 | 977.8 |
| `get` that finds a value | 430450 | 13.0 | 8.4 | 31.2 | 81.9 | 401.4 | 507.9 | 801.6 |
| `get` that finds none | 61566 | 44.2 | 27.6 | 63.5 | 376.8 | 475.1 | 606.2 | 914.7 |
| scan of a prefix | 96024 | 66.3 | 56.3 | 120.8 | 376.8 | 557.1 | 852.0 | 1120.8 |
| buffer the writes of a record | 300000 | 5.3 | 4.5 | 9.7 | 14.6 | 24.6 | 35.8 | 198.3 |
| commit | 300000 | 17.8 | 14.8 | 33.8 | 47.1 | 61.4 | 319.5 | 1296.0 |
| record, from arrival to commit | 300000 | 139.7 | 102.4 | 221.2 | 704.5 | 1081.3 | 1441.8 | 1870.6 |
| transaction of 128, while filling | 35944 | 1535.5 | 1474.6 | 1867.8 | 3080.2 | 5242.9 | 6815.7 | 7342.9 |

Slowest transactions, in milliseconds, and the second they ended at: 1.8 at 207.9, 1.8 at 200.1, 1.7 at 26.5, 1.7 at 183.0, 1.6 at 197.1, 1.6 at 0.2, 1.5 at 252.2, 1.5 at 247.0, 1.5 at 31.7, 1.5 at 43.9.

| | fill | steady |
|---|---|---|
| seconds | 61.7 | 300.0 |
| received, keys and values | 3973 MiB | 261 MiB |
| written, as the program asked | 9723 MiB | 1131 MiB |
| written, as Linux sent to the disk | 9726 MiB | 1131 MiB |
| read from the disk | 1757 MiB | 913 MiB |
| CPU seconds, all threads | 131.8 | 33.5 |
| slowest transaction, milliseconds | 7.3 | 1.8 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 13526 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.2 |
| CPU seconds to settle | 0.2 |
| written for each byte received, settled | 4.45 |
| files at the end | 23, 824 MiB |
| memory at most | 260 MiB |
| calls of merge operators | 2728608 |
| read | 742528 found, 61566 missing, digest fe267ae81a8761cc |
| contents | 8151965 pairs, digest 7f8830936df0f116 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 366.0 s |
| of that, counted by Linux as waiting for a disk | 5.8 s |
| CPU time, all threads | 168.7 s |
| `nvme2n1`: read, written | 2893, 10925 MiB |
| speed, both ways | 40 MB/s |
| requests | 413 a second, 94 KiB each |
| busy | 3% of the time |
| queue depth while busy | 2.7 |
