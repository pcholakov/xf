RocksDB, all phases: [("flushed bytes", 1943285215), ("compaction read bytes", 18940616763), ("compaction written bytes", 19743229409), ("write stall microseconds", 14745), ("block cache hits", 5196519), ("block cache misses", 726523)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/follower-rocksdb-uncompressed.csv statistics=results/nvme/follower-rocksdb-uncompressed.txt records=400000 compression=0 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 5507.8 | 5242.9 | 11272.2 | 16515.1 | 18991.6 |
| begin | 3125 | 1.9 | 1.4 | 7.4 | 18.4 | 336.8 |
| `get` that finds a value | 573967 | 5.7 | 1.4 | 79.9 | 368.6 | 812.3 |
| `get` that finds none | 82025 | 26.6 | 15.1 | 352.3 | 491.5 | 994.6 |
| scan of a prefix | 127988 | 62.4 | 19.5 | 442.4 | 688.1 | 1124.3 |
| buffer the writes of a record | 400000 | 4.1 | 2.1 | 17.9 | 26.6 | 107.8 |
| commit | 3125 | 679.4 | 688.1 | 901.1 | 1671.2 | 1745.3 |

Slowest transactions, in milliseconds, and the second they ended at: 19.0 at 14.0, 17.9 at 0.0, 16.9 at 0.1, 16.4 at 0.0, 15.4 at 0.2, 14.4 at 14.2, 14.3 at 14.5, 14.2 at 14.1, 14.0 at 14.4, 13.8 at 0.2.

| | fill | steady |
|---|---|---|
| seconds | 54.1 | 17.4 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 17460 MiB | 2709 MiB |
| written, as Linux sent to the disk | 17464 MiB | 2709 MiB |
| read from the disk | 5911 MiB | 4085 MiB |
| CPU seconds, all threads | 92.0 | 18.4 |
| slowest transaction, milliseconds | 13.1 | 19.0 |

| steady | |
|---|---|
| records a second, elapsed | 22975 |
| records a second, in the engine | 23240 |
| bytes in a record | 912 |
| seconds to settle afterwards | 2.8 |
| written for each byte received, settled | 9.27 |
| files at the end | 1576 MiB |
| memory at most | 259 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 81.3 s |
| of that, counted by Linux as waiting for a disk | 10.1 s |
| CPU time, all threads | 115.5 s |
| `nvme2n1`: read, written | 11826, 20738 MiB |
| speed, both ways | 420 MB/s |
| requests | 4377 a second, 94 KiB each |
| busy | 38% of the time |
| queue depth while busy | 2.4 |
