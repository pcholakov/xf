RocksDB, all phases: [("flushed bytes", 1113782151), ("compaction read bytes", 10717834505), ("compaction written bytes", 11139449297), ("write stall microseconds", 0), ("block cache hits", 4808658), ("block cache misses", 739437)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/busy-rocksdb.csv statistics=results/nvme/busy-rocksdb.txt records=400000 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 316.4 | 208.9 | 1376.3 | 2097.2 | 4981.2 |
| begin | 50000 | 0.3 | 0.3 | 0.9 | 3.3 | 19.3 |
| `get` that finds a value | 573967 | 5.4 | 1.4 | 45.1 | 311.3 | 614.9 |
| `get` that finds none | 82025 | 22.6 | 18.4 | 262.1 | 426.0 | 711.0 |
| scan of a prefix | 127988 | 56.2 | 28.2 | 376.8 | 524.3 | 2262.6 |
| buffer the writes of a record | 400000 | 3.1 | 1.7 | 12.3 | 21.5 | 49.6 |
| commit | 50000 | 48.1 | 45.1 | 102.4 | 139.3 | 1240.3 |

Slowest transactions, in milliseconds, and the second they ended at: 5.0 at 0.0, 3.7 at 12.1, 3.7 at 12.1, 3.5 at 12.0, 3.3 at 3.8, 3.1 at 11.8, 3.0 at 11.8, 2.9 at 0.7, 2.9 at 0.5, 2.6 at 11.8.

| | fill | steady |
|---|---|---|
| seconds | 53.0 | 16.1 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9661 MiB | 1632 MiB |
| written, as Linux sent to the disk | 9664 MiB | 1632 MiB |
| read from the disk | 1744 MiB | 1324 MiB |
| CPU seconds, all threads | 110.9 | 25.5 |
| slowest transaction, milliseconds | 6.7 | 5.0 |

| steady | |
|---|---|
| records a second, elapsed | 24830 |
| records a second, in the engine | 25288 |
| bytes in a record | 912 |
| seconds to settle afterwards | 4.4 |
| written for each byte received, settled | 5.83 |
| files at the end | 804 MiB |
| memory at most | 260 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 78.4 s |
| of that, counted by Linux as waiting for a disk | 5.2 s |
| CPU time, all threads | 143.1 s |
| `nvme2n1`: read, written | 3842, 11728 MiB |
| speed, both ways | 208 MB/s |
| requests | 2282 a second, 89 KiB each |
| busy | 18% of the time |
| queue depth while busy | 2.4 |
