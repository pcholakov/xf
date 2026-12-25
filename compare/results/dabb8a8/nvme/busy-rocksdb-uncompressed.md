RocksDB, all phases: [("flushed bytes", 1943346227), ("compaction read bytes", 19302471997), ("compaction written bytes", 20158279083), ("write stall microseconds", 54024), ("block cache hits", 5240889), ("block cache misses", 733520)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/busy-rocksdb-uncompressed.csv statistics=results/nvme/busy-rocksdb-uncompressed.txt records=400000 compression=0 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 379.0 | 270.3 | 1671.2 | 2490.4 | 4251.6 |
| begin | 50000 | 0.4 | 0.3 | 1.1 | 3.8 | 19.4 |
| `get` that finds a value | 573967 | 7.3 | 1.4 | 180.2 | 401.4 | 853.2 |
| `get` that finds none | 82025 | 35.6 | 15.4 | 376.8 | 516.1 | 863.0 |
| scan of a prefix | 127988 | 63.1 | 20.0 | 434.2 | 704.5 | 1388.7 |
| buffer the writes of a record | 400000 | 3.2 | 1.7 | 13.6 | 22.5 | 283.0 |
| commit | 50000 | 49.7 | 47.1 | 104.4 | 147.5 | 1250.7 |

Slowest transactions, in milliseconds, and the second they ended at: 4.3 at 17.6, 3.7 at 0.0, 3.6 at 0.1, 3.4 at 14.0, 3.3 at 0.0, 3.3 at 3.3, 3.2 at 4.6, 3.2 at 0.0, 3.2 at 12.0, 3.2 at 3.6.

| | fill | steady |
|---|---|---|
| seconds | 55.0 | 19.3 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 17865 MiB | 3211 MiB |
| written, as Linux sent to the disk | 17869 MiB | 3212 MiB |
| read from the disk | 6036 MiB | 4878 MiB |
| CPU seconds, all threads | 93.4 | 20.8 |
| slowest transaction, milliseconds | 43.7 | 4.3 |

| steady | |
|---|---|
| records a second, elapsed | 20770 |
| records a second, in the engine | 21109 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 9.25 |
| files at the end | 1603 MiB |
| memory at most | 240 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 80.0 s |
| of that, counted by Linux as waiting for a disk | 9.2 s |
| CPU time, all threads | 117.4 s |
| `nvme2n1`: read, written | 11993, 21136 MiB |
| speed, both ways | 434 MB/s |
| requests | 4527 a second, 94 KiB each |
| busy | 38% of the time |
| queue depth while busy | 2.6 |
