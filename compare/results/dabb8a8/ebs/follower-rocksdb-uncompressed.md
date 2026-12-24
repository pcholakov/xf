RocksDB, all phases: [("flushed bytes", 1943273516), ("compaction read bytes", 19151042873), ("compaction written bytes", 20020643072), ("write stall microseconds", 101330), ("block cache hits", 5236079), ("block cache misses", 730310)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/follower-rocksdb-uncompressed.csv statistics=results/ebs/follower-rocksdb-uncompressed.txt records=400000 compression=0 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 18894.6 | 17301.5 | 52428.8 | 75497.5 | 87314.1 |
| begin | 3125 | 1.6 | 1.4 | 6.3 | 8.1 | 16.6 |
| `get` that finds a value | 573967 | 24.2 | 1.5 | 999.4 | 1310.7 | 5210.3 |
| `get` that finds none | 82025 | 110.6 | 17.4 | 1179.6 | 1802.2 | 3023.2 |
| scan of a prefix | 127988 | 250.8 | 25.6 | 1572.9 | 2359.3 | 3983.1 |
| buffer the writes of a record | 400000 | 4.5 | 2.2 | 21.0 | 32.3 | 102.9 |
| commit | 3125 | 691.2 | 688.1 | 983.0 | 1671.2 | 1702.0 |

Slowest transactions, in milliseconds, and the second they ended at: 87.3 at 35.5, 84.1 at 35.2, 77.2 at 52.8, 74.6 at 35.9, 72.8 at 0.6, 70.5 at 35.1, 70.2 at 52.7, 69.6 at 0.1, 69.1 at 52.9, 67.2 at 0.3.

| | fill | steady |
|---|---|---|
| seconds | 72.1 | 59.2 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 17196 MiB | 3748 MiB |
| written, as Linux sent to the disk | 17201 MiB | 3749 MiB |
| read from the disk | 6535 MiB | 5269 MiB |
| CPU seconds, all threads | 92.9 | 25.5 |
| slowest transaction, milliseconds | 34.1 | 87.3 |

| steady | |
|---|---|
| records a second, elapsed | 6751 |
| records a second, in the engine | 6774 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 10.79 |
| files at the end | 1591 MiB |
| memory at most | 239 MiB |
| calls of merge operators | 2800071 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 145.2 s |
| of that, counted by Linux as waiting for a disk | 57.2 s |
| CPU time, all threads | 121.7 s |
| `nvme1n1`: read, written | 12930, 21005 MiB |
| speed, both ways | 245 MB/s |
| requests | 1634 a second, 147 KiB each |
| busy | 79% of the time |
| queue depth while busy | 3.6 |
