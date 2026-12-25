RocksDB, all phases: [("flushed bytes", 1113802871), ("compaction read bytes", 11137034193), ("compaction written bytes", 11491703469), ("write stall microseconds", 0), ("block cache hits", 4699993), ("block cache misses", 758288)]
rocksdb /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/typical-rocksdb.csv statistics=results/ebs/typical-rocksdb.txt records=400000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 140.7 | 22.5 | 1835.0 | 3932.2 | 9777.9 |
| begin | 200000 | 0.2 | 0.2 | 0.9 | 1.2 | 212.3 |
| `get` that finds a value | 573967 | 8.7 | 1.4 | 45.1 | 950.3 | 1857.6 |
| `get` that finds none | 82025 | 39.3 | 20.0 | 917.5 | 1212.4 | 2220.4 |
| scan of a prefix | 127988 | 125.1 | 30.2 | 1146.9 | 1900.5 | 3236.5 |
| buffer the writes of a record | 400000 | 2.8 | 1.5 | 13.1 | 24.1 | 41.5 |
| commit | 200000 | 13.7 | 11.5 | 47.1 | 63.5 | 1302.6 |

Slowest transactions, in milliseconds, and the second they ended at: 9.8 at 24.2, 9.6 at 24.1, 8.1 at 24.7, 6.9 at 24.3, 6.8 at 24.1, 6.8 at 24.5, 6.6 at 24.5, 6.5 at 24.3, 6.5 at 23.7, 6.5 at 24.8.

| | fill | steady |
|---|---|---|
| seconds | 71.1 | 28.5 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10076 MiB | 1433 MiB |
| written, as Linux sent to the disk | 10080 MiB | 1434 MiB |
| read from the disk | 2045 MiB | 1180 MiB |
| CPU seconds, all threads | 119.2 | 26.2 |
| slowest transaction, milliseconds | 23.6 | 9.8 |

| steady | |
|---|---|
| records a second, elapsed | 14017 |
| records a second, in the engine | 14210 |
| bytes in a record | 912 |
| seconds to settle afterwards | 9.0 |
| CPU seconds to settle | 5.0 |
| written for each byte received, settled | 5.60 |
| files at the end | 22, 792 MiB |
| memory at most | 266 MiB |
| calls of merge operators | 2800090 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 115.3 s |
| of that, counted by Linux as waiting for a disk | 23.6 s |
| CPU time, all threads | 153.3 s |
| `nvme1n1`: read, written | 4058, 12068 MiB |
| speed, both ways | 147 MB/s |
| requests | 891 a second, 161 KiB each |
| busy | 53% of the time |
| queue depth while busy | 3.3 |
