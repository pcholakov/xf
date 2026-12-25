RocksDB, all phases: [("flushed bytes", 1866629129), ("compaction read bytes", 20159157107), ("compaction written bytes", 20918092747), ("write stall microseconds", 0), ("block cache hits", 5026335), ("block cache misses", 699504)]
rocksdb /mnt/nvme/xf-v4/store partitions=1 retained=200000 timeline=final/nvme/hard-paced-1000-rocksdb.csv random=100 batch=32 rate=1000 records=300000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 299958 | 78.3 | 32.8 | 124.9 | 770.0 | 1441.8 | 1998.8 | 2557.0 |
| begin | 299958 | 1.6 | 2.3 | 2.4 | 2.7 | 8.1 | 10.0 | 1041.4 |
| `get` that finds a value | 430450 | 11.4 | 5.2 | 23.0 | 62.5 | 393.2 | 516.1 | 917.3 |
| `get` that finds none | 61566 | 33.2 | 20.0 | 55.3 | 344.1 | 483.3 | 622.6 | 946.0 |
| scan of a prefix | 96024 | 97.0 | 84.0 | 258.0 | 475.1 | 720.9 | 999.4 | 1543.0 |
| buffer the writes of a record | 300000 | 5.2 | 4.5 | 9.7 | 14.6 | 19.5 | 34.8 | 726.7 |
| commit | 299958 | 17.1 | 14.6 | 32.8 | 46.1 | 63.5 | 426.0 | 1524.1 |
| record, from arrival to commit | 300000 | 144.3 | 100.4 | 196.6 | 852.0 | 1540.1 | 2228.2 | 3379.8 |
| transaction of 128, while filling | 35944 | 1676.5 | 1507.3 | 2424.8 | 4325.4 | 6291.5 | 7864.3 | 9960.3 |

Slowest transactions, in milliseconds, and the second they ended at: 2.6 at 0.0, 2.5 at 0.0, 2.4 at 0.1, 2.4 at 115.7, 2.4 at 3.6, 2.4 at 5.2, 2.3 at 1.8, 2.3 at 4.9, 2.3 at 4.8, 2.2 at 3.6.

| | fill | steady |
|---|---|---|
| seconds | 69.9 | 300.0 |
| received, keys and values | 3973 MiB | 261 MiB |
| written, as the program asked | 17658 MiB | 2713 MiB |
| written, as Linux sent to the disk | 17662 MiB | 2714 MiB |
| read from the disk | 6897 MiB | 3199 MiB |
| CPU seconds, all threads | 145.9 | 40.2 |
| slowest transaction, milliseconds | 10.0 | 2.6 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 12781 |
| bytes in a record | 912 |
| seconds to settle afterwards | 12.5 |
| CPU seconds to settle | 8.9 |
| written for each byte received, settled | 15.62 |
| files at the end | 33, 1477 MiB |
| memory at most | 255 MiB |
| calls of merge operators | 2728608 |
| read | 742528 found, 61566 missing, digest 7b9ef71bdb771285 |
| contents | 8151965 pairs, digest 92f05902dba56a3d |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 390.2 s |
| of that, counted by Linux as waiting for a disk | 15.4 s |
| CPU time, all threads | 198.9 s |
| `nvme2n1`: read, written | 12516, 21788 MiB |
| speed, both ways | 92 MB/s |
| requests | 959 a second, 94 KiB each |
| busy | 10% of the time |
| queue depth while busy | 2.2 |
