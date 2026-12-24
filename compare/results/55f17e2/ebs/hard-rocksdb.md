RocksDB, all phases: [("flushed bytes", 1906440923), ("compaction read bytes", 19132285918), ("compaction written bytes", 19871284886), ("write stall microseconds", 0), ("block cache hits", 5400447), ("block cache misses", 734383)]
rocksdb /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/hard-rocksdb.csv statistics=results/ebs/hard-rocksdb.txt records=400000 batch=2 random=100

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 296.9 | 24.6 | 3342.3 | 5374.0 | 10075.0 |
| begin | 200000 | 0.3 | 0.2 | 1.1 | 1.9 | 24.7 |
| `get` that finds a value | 573967 | 24.0 | 1.5 | 1015.8 | 1310.7 | 2560.0 |
| `get` that finds none | 82025 | 100.1 | 17.9 | 1212.4 | 1769.5 | 3091.0 |
| scan of a prefix | 127988 | 257.4 | 75.8 | 1540.1 | 2424.8 | 5133.3 |
| buffer the writes of a record | 400000 | 3.1 | 1.6 | 13.8 | 26.1 | 101.1 |
| commit | 200000 | 15.8 | 12.0 | 53.2 | 73.7 | 1262.8 |

Slowest transactions, in milliseconds, and the second they ended at: 10.1 at 44.3, 9.6 at 44.6, 9.2 at 45.2, 9.1 at 53.9, 8.9 at 48.3, 8.8 at 44.2, 8.4 at 46.4, 8.2 at 45.1, 8.1 at 45.3, 8.1 at 44.7.

| | fill | steady |
|---|---|---|
| seconds | 80.6 | 59.9 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 17015 MiB | 3696 MiB |
| written, as Linux sent to the disk | 17019 MiB | 3697 MiB |
| read from the disk | 6710 MiB | 5059 MiB |
| CPU seconds, all threads | 129.2 | 38.8 |
| slowest transaction, milliseconds | 26.0 | 10.1 |

| steady | |
|---|---|
| records a second, elapsed | 6682 |
| records a second, in the engine | 6735 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.8 |
| CPU seconds to settle | 0.6 |
| written for each byte received, settled | 10.80 |
| files at the end | 33, 1524 MiB |
| memory at most | 246 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 2cddcf9367f42dea |
| contents | 8153498 pairs, digest f5723957ce5b99f2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 156.9 s |
| of that, counted by Linux as waiting for a disk | 56.4 s |
| CPU time, all threads | 172.2 s |
| `nvme1n1`: read, written | 13006, 20827 MiB |
| speed, both ways | 226 MB/s |
| requests | 1517 a second, 146 KiB each |
| busy | 77% of the time |
| queue depth while busy | 3.4 |
