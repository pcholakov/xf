RocksDB, all phases: [("flushed bytes", 1039938790), ("compaction read bytes", 8998366755), ("compaction written bytes", 9424236017), ("write stall microseconds", 0), ("block cache hits", 3943126), ("block cache misses", 548304)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results-after/nvme/slow-paced-rocksdb.csv statistics=results-after/nvme/slow-paced-rocksdb.txt records=400000 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 99999 | 48.1 | 10.8 | 573.4 | 1212.4 | 1877.9 |
| begin | 99999 | 0.4 | 0.3 | 1.1 | 4.2 | 282.6 |
| `get` that finds a value | 143465 | 8.8 | 2.0 | 159.7 | 417.8 | 864.1 |
| `get` that finds none | 20536 | 34.7 | 22.5 | 360.4 | 426.0 | 752.7 |
| scan of a prefix | 32020 | 53.9 | 32.8 | 376.8 | 516.1 | 895.5 |
| buffer the writes of a record | 100000 | 2.5 | 1.4 | 9.7 | 19.5 | 31.8 |
| commit | 99999 | 8.1 | 5.0 | 32.8 | 47.1 | 1112.9 |
| record, from arrival to commit | 100000 | 104.1 | 67.6 | 639.0 | 1278.0 | 2025.5 |

Slowest transactions, in milliseconds, and the second they ended at: 1.9 at 2.1, 1.7 at 5.7, 1.7 at 3.8, 1.6 at 2.5, 1.6 at 7.7, 1.6 at 2.2, 1.5 at 16.6, 1.5 at 6.4, 1.5 at 2.1, 1.5 at 2.3.

| | fill | steady |
|---|---|---|
| seconds | 53.3 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 9665 MiB | 313 MiB |
| written, as Linux sent to the disk | 9669 MiB | 313 MiB |
| read from the disk | 1864 MiB | 400 MiB |
| CPU seconds, all threads | 111.4 | 6.6 |
| slowest transaction, milliseconds | 6.2 | 1.9 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 20811 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 3.64 |
| files at the end | 813 MiB |
| memory at most | 257 MiB |
| calls of merge operators | 2585604 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 156.4 s |
| of that, counted by Linux as waiting for a disk | 3.4 s |
| CPU time, all threads | 120.7 s |
| `nvme2n1`: read, written | 2380, 10019 MiB |
| speed, both ways | 83 MB/s |
| requests | 835 a second, 97 KiB each |
| busy | 5% of the time |
| queue depth while busy | 3.0 |
