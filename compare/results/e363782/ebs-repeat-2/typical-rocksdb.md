RocksDB, all phases: [("flushed bytes", 1113808829), ("compaction read bytes", 11170977512), ("compaction written bytes", 11542399082), ("write stall microseconds", 0), ("block cache hits", 4829584), ("block cache misses", 756980)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-long/ebs-repeat-2/typical-rocksdb.csv statistics=results-long/ebs-repeat-2/typical-rocksdb.txt records=400000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 151.1 | 22.0 | 2064.4 | 3866.6 | 8764.7 |
| begin | 200000 | 0.2 | 0.2 | 1.0 | 1.2 | 20.3 |
| `get` that finds a value | 573967 | 10.0 | 1.4 | 49.2 | 1048.6 | 3194.6 |
| `get` that finds none | 82025 | 51.2 | 18.9 | 999.4 | 1245.2 | 2326.2 |
| scan of a prefix | 127988 | 128.4 | 29.2 | 1114.1 | 1900.5 | 8427.0 |
| buffer the writes of a record | 400000 | 2.8 | 1.5 | 12.8 | 23.0 | 36.4 |
| commit | 200000 | 13.3 | 11.0 | 46.1 | 62.5 | 1252.2 |

Slowest transactions, in milliseconds, and the second they ended at: 8.8 at 22.3, 8.5 at 0.0, 8.1 at 24.5, 8.0 at 25.1, 7.9 at 25.0, 7.4 at 24.7, 7.2 at 24.5, 7.1 at 30.6, 7.0 at 25.2, 6.9 at 17.1.

| | fill | steady |
|---|---|---|
| seconds | 59.4 | 30.6 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10008 MiB | 1447 MiB |
| written, as Linux sent to the disk | 10011 MiB | 1447 MiB |
| read from the disk | 1523 MiB | 1076 MiB |
| CPU seconds, all threads | 110.6 | 25.3 |
| slowest transaction, milliseconds | 35.4 | 8.8 |

| steady | |
|---|---|
| records a second, elapsed | 13072 |
| records a second, in the engine | 13239 |
| bytes in a record | 912 |
| seconds to settle afterwards | 9.6 |
| CPU seconds to settle | 5.2 |
| written for each byte received, settled | 5.93 |
| files at the end | 794 MiB |
| memory at most | 277 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 106.1 s |
| of that, counted by Linux as waiting for a disk | 23.7 s |
| CPU time, all threads | 143.9 s |
| `nvme1n1`: read, written | 3504, 12115 MiB |
| speed, both ways | 154 MB/s |
| requests | 949 a second, 159 KiB each |
| busy | 56% of the time |
| queue depth while busy | 3.4 |
