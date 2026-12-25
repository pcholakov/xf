RocksDB, all phases: [("flushed bytes", 1943377899), ("compaction read bytes", 19818519335), ("compaction written bytes", 20659344689), ("write stall microseconds", 53050), ("block cache hits", 5255644), ("block cache misses", 738386)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/typical-rocksdb-uncompressed.csv statistics=results/ebs/typical-rocksdb-uncompressed.txt records=400000 compression=0 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 287.3 | 24.6 | 3473.4 | 5898.2 | 13048.1 |
| begin | 200000 | 0.3 | 0.2 | 1.1 | 1.5 | 40.8 |
| `get` that finds a value | 573967 | 24.9 | 1.5 | 999.4 | 1310.7 | 2940.8 |
| `get` that finds none | 82025 | 101.6 | 16.9 | 1179.6 | 1769.5 | 4887.5 |
| scan of a prefix | 127988 | 237.0 | 26.1 | 1572.9 | 2359.3 | 8722.9 |
| buffer the writes of a record | 400000 | 3.1 | 1.6 | 13.8 | 25.6 | 53.6 |
| commit | 200000 | 15.9 | 12.3 | 53.2 | 71.7 | 1354.0 |

Slowest transactions, in milliseconds, and the second they ended at: 13.0 at 0.4, 10.7 at 53.2, 10.4 at 1.0, 10.4 at 36.7, 10.2 at 36.3, 9.6 at 36.7, 9.5 at 0.6, 9.4 at 37.1, 9.3 at 53.3, 9.3 at 0.4.

| | fill | steady |
|---|---|---|
| seconds | 72.9 | 57.9 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 17448 MiB | 3156 MiB |
| written, as Linux sent to the disk | 17452 MiB | 3157 MiB |
| read from the disk | 6289 MiB | 4896 MiB |
| CPU seconds, all threads | 94.6 | 25.4 |
| slowest transaction, milliseconds | 29.9 | 13.0 |

| steady | |
|---|---|
| records a second, elapsed | 6909 |
| records a second, in the engine | 6962 |
| bytes in a record | 912 |
| seconds to settle afterwards | 11.6 |
| written for each byte received, settled | 11.82 |
| files at the end | 1559 MiB |
| memory at most | 241 MiB |
| calls of merge operators | 2800076 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 158.0 s |
| of that, counted by Linux as waiting for a disk | 47.0 s |
| CPU time, all threads | 126.7 s |
| `nvme1n1`: read, written | 13366, 21778 MiB |
| speed, both ways | 233 MB/s |
| requests | 1698 a second, 134 KiB each |
| busy | 81% of the time |
| queue depth while busy | 3.5 |
