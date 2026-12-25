RocksDB, all phases: [("flushed bytes", 1113713560), ("compaction read bytes", 10879869289), ("compaction written bytes", 11275809245), ("write stall microseconds", 0), ("block cache hits", 4837869), ("block cache misses", 744128)]
rocksdb /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/follower-rocksdb.csv statistics=results/nvme/follower-rocksdb.txt records=400000 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 4948.4 | 4718.6 | 10747.9 | 14417.9 | 26217.0 |
| begin | 3125 | 1.5 | 1.3 | 6.3 | 9.2 | 20.0 |
| `get` that finds a value | 573967 | 5.2 | 1.3 | 43.0 | 294.9 | 641.8 |
| `get` that finds none | 82025 | 21.3 | 18.4 | 163.8 | 401.4 | 744.7 |
| scan of a prefix | 127988 | 54.9 | 27.1 | 393.2 | 540.7 | 1011.8 |
| buffer the writes of a record | 400000 | 3.9 | 2.0 | 16.1 | 25.1 | 44.2 |
| commit | 3125 | 670.6 | 671.7 | 917.5 | 1572.9 | 1843.8 |

Slowest transactions, in milliseconds, and the second they ended at: 26.2 at 0.0, 21.9 at 0.0, 15.2 at 0.4, 14.3 at 0.4, 14.3 at 13.1, 14.2 at 0.2, 13.6 at 0.1, 13.2 at 12.9, 13.2 at 13.3, 12.7 at 13.6.

| | fill | steady |
|---|---|---|
| seconds | 53.1 | 15.7 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9821 MiB | 1378 MiB |
| written, as Linux sent to the disk | 9824 MiB | 1378 MiB |
| read from the disk | 1832 MiB | 1033 MiB |
| CPU seconds, all threads | 112.5 | 23.3 |
| slowest transaction, milliseconds | 7.4 | 26.2 |

| steady | |
|---|---|
| records a second, elapsed | 25534 |
| records a second, in the engine | 25867 |
| bytes in a record | 912 |
| seconds to settle afterwards | 6.3 |
| CPU seconds to settle | 5.3 |
| written for each byte received, settled | 5.74 |
| files at the end | 22, 792 MiB |
| memory at most | 265 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 79.5 s |
| of that, counted by Linux as waiting for a disk | 5.2 s |
| CPU time, all threads | 144.0 s |
| `nvme2n1`: read, written | 3668, 11860 MiB |
| speed, both ways | 205 MB/s |
| requests | 2201 a second, 91 KiB each |
| busy | 17% of the time |
| queue depth while busy | 2.5 |
