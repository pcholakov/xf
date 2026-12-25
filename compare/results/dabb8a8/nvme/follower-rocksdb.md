RocksDB, all phases: [("flushed bytes", 1113713567), ("compaction read bytes", 10900304786), ("compaction written bytes", 11330244899), ("write stall microseconds", 0), ("block cache hits", 4774245), ("block cache misses", 743973)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/follower-rocksdb.csv statistics=results/nvme/follower-rocksdb.txt records=400000 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 5180.1 | 4849.7 | 11534.3 | 17301.5 | 25786.2 |
| begin | 3125 | 1.6 | 1.4 | 6.5 | 8.4 | 22.1 |
| `get` that finds a value | 573967 | 5.4 | 1.3 | 46.1 | 319.5 | 785.6 |
| `get` that finds none | 82025 | 22.8 | 17.9 | 270.3 | 417.8 | 625.5 |
| scan of a prefix | 127988 | 59.0 | 28.7 | 393.2 | 540.7 | 2296.8 |
| buffer the writes of a record | 400000 | 4.0 | 2.1 | 16.1 | 25.1 | 44.6 |
| commit | 3125 | 663.3 | 671.7 | 884.7 | 1540.1 | 1679.0 |

Slowest transactions, in milliseconds, and the second they ended at: 25.8 at 0.0, 18.6 at 11.3, 16.8 at 11.1, 16.8 at 0.2, 16.1 at 0.0, 14.8 at 11.5, 14.6 at 11.0, 14.5 at 11.7, 14.4 at 11.1, 14.3 at 12.0.

| | fill | steady |
|---|---|---|
| seconds | 54.5 | 16.4 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9929 MiB | 1610 MiB |
| written, as Linux sent to the disk | 9933 MiB | 1610 MiB |
| read from the disk | 1912 MiB | 1352 MiB |
| CPU seconds, all threads | 111.8 | 25.1 |
| slowest transaction, milliseconds | 7.1 | 25.8 |

| steady | |
|---|---|
| records a second, elapsed | 24411 |
| records a second, in the engine | 24710 |
| bytes in a record | 912 |
| seconds to settle afterwards | 4.0 |
| written for each byte received, settled | 5.58 |
| files at the end | 808 MiB |
| memory at most | 275 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 79.7 s |
| of that, counted by Linux as waiting for a disk | 5.2 s |
| CPU time, all threads | 143.2 s |
| `nvme2n1`: read, written | 4020, 11911 MiB |
| speed, both ways | 210 MB/s |
| requests | 2320 a second, 88 KiB each |
| busy | 18% of the time |
| queue depth while busy | 2.4 |
