RocksDB, all phases: [("flushed bytes", 1107958310), ("compaction read bytes", 7875728009), ("compaction written bytes", 8319066452), ("write stall microseconds", 0), ("block cache hits", 4252901), ("block cache misses", 540088)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/paced-rocksdb-128mib.csv statistics=results/nvme/paced-rocksdb-128mib.txt records=400000 memory=128 batch=32 rate=4000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 396449 | 37.6 | 10.0 | 409.6 | 753.7 | 3539.9 |
| begin | 396449 | 0.3 | 0.3 | 0.6 | 3.8 | 793.9 |
| `get` that finds a value | 573967 | 5.5 | 1.9 | 43.0 | 180.2 | 553.0 |
| `get` that finds none | 82025 | 21.1 | 5.6 | 163.8 | 385.0 | 820.8 |
| scan of a prefix | 127988 | 46.1 | 25.1 | 254.0 | 450.6 | 844.5 |
| buffer the writes of a record | 400000 | 2.4 | 1.3 | 9.2 | 15.9 | 105.4 |
| commit | 396449 | 7.6 | 4.7 | 25.6 | 39.9 | 1701.6 |
| record, from arrival to commit | 400000 | 96.9 | 64.5 | 516.1 | 1114.1 | 5332.4 |

Slowest transactions, in milliseconds, and the second they ended at: 3.5 at 0.1, 1.8 at 0.2, 1.8 at 0.5, 1.8 at 0.1, 1.8 at 43.5, 1.8 at 87.1, 1.7 at 37.3, 1.7 at 80.8, 1.7 at 31.1, 1.6 at 49.7.

| | fill | steady |
|---|---|---|
| seconds | 51.2 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 7752 MiB | 1240 MiB |
| written, as Linux sent to the disk | 7754 MiB | 1240 MiB |
| read from the disk | 1233 MiB | 1070 MiB |
| CPU seconds, all threads | 97.5 | 23.8 |
| slowest transaction, milliseconds | 6.4 | 3.5 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 26862 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 3.56 |
| files at the end | 823 MiB |
| memory at most | 320 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 154.8 s |
| of that, counted by Linux as waiting for a disk | 4.3 s |
| CPU time, all threads | 124.0 s |
| `nvme2n1`: read, written | 2537, 9022 MiB |
| speed, both ways | 78 MB/s |
| requests | 839 a second, 91 KiB each |
| busy | 5% of the time |
| queue depth while busy | 2.9 |
