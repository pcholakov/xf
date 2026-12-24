RocksDB, all phases: [("flushed bytes", 1943382644), ("compaction read bytes", 24342887934), ("compaction written bytes", 25257059347), ("write stall microseconds", 68213), ("block cache hits", 5311940), ("block cache misses", 811108)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-long/ebs-repeat-2/typical-rocksdb-uncompressed.csv statistics=results-long/ebs-repeat-2/typical-rocksdb-uncompressed.txt records=400000 compression=0 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 330.2 | 24.1 | 3473.4 | 5374.0 | 11636.0 |
| begin | 200000 | 0.3 | 0.2 | 1.1 | 3.5 | 835.1 |
| `get` that finds a value | 573967 | 26.3 | 1.5 | 999.4 | 1310.7 | 3291.9 |
| `get` that finds none | 82025 | 165.2 | 16.1 | 1245.2 | 1867.8 | 3297.6 |
| scan of a prefix | 127988 | 257.6 | 25.6 | 1540.1 | 2293.8 | 6795.0 |
| buffer the writes of a record | 400000 | 3.1 | 1.6 | 13.6 | 25.6 | 106.9 |
| commit | 200000 | 15.7 | 11.8 | 51.2 | 69.6 | 1247.0 |

Slowest transactions, in milliseconds, and the second they ended at: 11.6 at 41.4, 10.9 at 63.1, 10.0 at 24.6, 9.7 at 30.1, 9.7 at 63.6, 9.5 at 63.3, 9.5 at 29.7, 9.2 at 63.5, 9.2 at 63.4, 9.0 at 63.9.

| | fill | steady |
|---|---|---|
| seconds | 90.4 | 66.5 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 19491 MiB | 5175 MiB |
| written, as Linux sent to the disk | 19495 MiB | 5176 MiB |
| read from the disk | 8084 MiB | 7077 MiB |
| CPU seconds, all threads | 98.2 | 29.2 |
| slowest transaction, milliseconds | 20.7 | 11.6 |

| steady | |
|---|---|
| records a second, elapsed | 6015 |
| records a second, in the engine | 6057 |
| bytes in a record | 912 |
| seconds to settle afterwards | 15.6 |
| CPU seconds to settle | 3.6 |
| written for each byte received, settled | 18.55 |
| files at the end | 1526 MiB |
| memory at most | 240 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 191.4 s |
| of that, counted by Linux as waiting for a disk | 86.7 s |
| CPU time, all threads | 134.5 s |
| `nvme1n1`: read, written | 17866, 26004 MiB |
| speed, both ways | 240 MB/s |
| requests | 1587 a second, 148 KiB each |
| busy | 81% of the time |
| queue depth while busy | 3.4 |
