RocksDB, all phases: [("flushed bytes", 1786992450), ("compaction read bytes", 15455634126), ("compaction written bytes", 16207653576), ("write stall microseconds", 0), ("block cache hits", 4501337), ("block cache misses", 536403)]
rocksdb /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/hard-slow-paced-rocksdb.csv statistics=results/nvme/hard-slow-paced-rocksdb.txt records=400000 batch=32 rate=1000 records=100000 random=100

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 99991 | 78.4 | 32.3 | 720.9 | 1278.0 | 2100.4 |
| begin | 99991 | 2.1 | 2.2 | 6.4 | 13.1 | 263.2 |
| `get` that finds a value | 143465 | 14.2 | 9.2 | 204.8 | 393.2 | 673.6 |
| `get` that finds none | 20536 | 37.7 | 22.0 | 327.7 | 442.4 | 682.7 |
| scan of a prefix | 32020 | 79.6 | 62.5 | 401.4 | 540.7 | 924.9 |
| buffer the writes of a record | 100000 | 5.2 | 4.2 | 12.8 | 14.3 | 31.9 |
| commit | 99991 | 17.5 | 14.3 | 41.0 | 51.2 | 1209.2 |
| record, from arrival to commit | 100000 | 180.7 | 131.1 | 852.0 | 1376.3 | 2428.8 |

Slowest transactions, in milliseconds, and the second they ended at: 2.1 at 0.3, 2.1 at 0.4, 2.0 at 0.4, 2.0 at 0.4, 2.0 at 2.2, 1.9 at 0.8, 1.9 at 0.8, 1.9 at 1.9, 1.9 at 4.0, 1.9 at 0.1.

| | fill | steady |
|---|---|---|
| seconds | 55.4 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 16295 MiB | 863 MiB |
| written, as Linux sent to the disk | 16299 MiB | 864 MiB |
| read from the disk | 6378 MiB | 1047 MiB |
| CPU seconds, all threads | 120.7 | 12.2 |
| slowest transaction, milliseconds | 7.6 | 2.1 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 12761 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 9.98 |
| files at the end | 37, 1509 MiB |
| memory at most | 256 MiB |
| calls of merge operators | 2585604 |
| read | 247523 found, 20536 missing, digest 1ddc1e529588b6a2 |
| contents | 8148888 pairs, digest 1f973a000cf7928a |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 161.1 s |
| of that, counted by Linux as waiting for a disk | 6.8 s |
| CPU time, all threads | 136.0 s |
| `nvme2n1`: read, written | 8458, 17210 MiB |
| speed, both ways | 167 MB/s |
| requests | 1706 a second, 96 KiB each |
| busy | 14% of the time |
| queue depth while busy | 2.7 |
