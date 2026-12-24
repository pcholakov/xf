RocksDB, all phases: [("flushed bytes", 1113809625), ("compaction read bytes", 11808773088), ("compaction written bytes", 12204638048), ("write stall microseconds", 0), ("block cache hits", 4764642), ("block cache misses", 775760)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/typical-rocksdb.csv statistics=results/ebs/typical-rocksdb.txt records=400000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 198.3 | 23.0 | 2162.7 | 3211.3 | 9197.1 |
| begin | 200000 | 0.2 | 0.2 | 1.0 | 1.2 | 22.0 |
| `get` that finds a value | 573967 | 15.0 | 1.4 | 753.7 | 1081.3 | 3076.4 |
| `get` that finds none | 82025 | 85.9 | 20.0 | 1015.8 | 1409.0 | 3449.6 |
| scan of a prefix | 127988 | 155.8 | 43.0 | 1146.9 | 1966.1 | 6557.9 |
| buffer the writes of a record | 400000 | 2.9 | 1.5 | 13.1 | 24.6 | 45.1 |
| commit | 200000 | 14.4 | 11.5 | 49.2 | 63.5 | 1390.8 |

Slowest transactions, in milliseconds, and the second they ended at: 9.2 at 0.0, 6.5 at 0.0, 6.3 at 0.7, 5.7 at 15.7, 5.1 at 1.4, 5.1 at 2.1, 5.0 at 33.5, 5.0 at 1.4, 5.0 at 26.2, 5.0 at 34.1.

| | fill | steady |
|---|---|---|
| seconds | 59.8 | 40.1 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10002 MiB | 2124 MiB |
| written, as Linux sent to the disk | 10005 MiB | 2124 MiB |
| read from the disk | 1561 MiB | 1837 MiB |
| CPU seconds, all threads | 111.5 | 32.2 |
| slowest transaction, milliseconds | 31.9 | 9.2 |

| steady | |
|---|---|
| records a second, elapsed | 9985 |
| records a second, in the engine | 10087 |
| bytes in a record | 912 |
| seconds to settle afterwards | 9.0 |
| written for each byte received, settled | 7.77 |
| files at the end | 788 MiB |
| memory at most | 284 MiB |
| calls of merge operators | 2800094 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 115.2 s |
| of that, counted by Linux as waiting for a disk | 28.1 s |
| CPU time, all threads | 151.6 s |
| `nvme1n1`: read, written | 4226, 12746 MiB |
| speed, both ways | 155 MB/s |
| requests | 1025 a second, 147 KiB each |
| busy | 59% of the time |
| queue depth while busy | 3.3 |
