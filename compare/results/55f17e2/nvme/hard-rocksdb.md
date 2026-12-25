RocksDB, all phases: [("flushed bytes", 1906433917), ("compaction read bytes", 18859346174), ("compaction written bytes", 19684376169), ("write stall microseconds", 0), ("block cache hits", 5295517), ("block cache misses", 730673)]
rocksdb /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/hard-rocksdb.csv statistics=results/nvme/hard-rocksdb.txt records=400000 batch=2 random=100

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 112.6 | 22.5 | 1048.6 | 1703.9 | 3273.9 |
| begin | 200000 | 0.2 | 0.2 | 1.0 | 1.5 | 33.8 |
| `get` that finds a value | 573967 | 8.5 | 1.4 | 192.5 | 417.8 | 1056.1 |
| `get` that finds none | 82025 | 35.2 | 15.6 | 376.8 | 507.9 | 1177.5 |
| scan of a prefix | 127988 | 85.6 | 71.7 | 458.8 | 720.9 | 1111.3 |
| buffer the writes of a record | 400000 | 2.7 | 1.5 | 12.3 | 21.0 | 43.3 |
| commit | 200000 | 13.5 | 11.3 | 45.1 | 62.5 | 1258.0 |

Slowest transactions, in milliseconds, and the second they ended at: 3.3 at 21.2, 3.3 at 12.1, 3.2 at 21.3, 2.9 at 21.7, 2.8 at 21.3, 2.8 at 14.1, 2.8 at 12.3, 2.7 at 16.5, 2.6 at 12.3, 2.5 at 12.7.

| | fill | steady |
|---|---|---|
| seconds | 63.1 | 22.9 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 17117 MiB | 2620 MiB |
| written, as Linux sent to the disk | 17121 MiB | 2620 MiB |
| read from the disk | 7386 MiB | 4459 MiB |
| CPU seconds, all threads | 126.5 | 29.9 |
| slowest transaction, milliseconds | 7.4 | 3.3 |

| steady | |
|---|---|
| records a second, elapsed | 17464 |
| records a second, in the engine | 17755 |
| bytes in a record | 912 |
| seconds to settle afterwards | 7.5 |
| CPU seconds to settle | 5.4 |
| written for each byte received, settled | 9.99 |
| files at the end | 32, 1511 MiB |
| memory at most | 251 MiB |
| calls of merge operators | 2800081 |
| read | 989935 found, 82025 missing, digest 2cddcf9367f42dea |
| contents | 8153498 pairs, digest f5723957ce5b99f2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 100.4 s |
| of that, counted by Linux as waiting for a disk | 12.3 s |
| CPU time, all threads | 165.1 s |
| `nvme2n1`: read, written | 14063, 20646 MiB |
| speed, both ways | 363 MB/s |
| requests | 3913 a second, 91 KiB each |
| busy | 37% of the time |
| queue depth while busy | 2.2 |
