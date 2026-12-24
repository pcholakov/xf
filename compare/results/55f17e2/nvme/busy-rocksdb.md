RocksDB, all phases: [("flushed bytes", 1113757620), ("compaction read bytes", 10852316124), ("compaction written bytes", 11263583739), ("write stall microseconds", 0), ("block cache hits", 4787073), ("block cache misses", 743942)]
rocksdb /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/busy-rocksdb.csv statistics=results/nvme/busy-rocksdb.txt records=400000 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 318.9 | 213.0 | 1376.3 | 2097.2 | 4006.3 |
| begin | 50000 | 0.3 | 0.3 | 0.9 | 3.3 | 19.2 |
| `get` that finds a value | 573967 | 5.7 | 1.4 | 49.2 | 319.5 | 912.2 |
| `get` that finds none | 82025 | 23.4 | 19.5 | 208.9 | 417.8 | 786.1 |
| scan of a prefix | 127988 | 55.2 | 28.2 | 376.8 | 516.1 | 1056.2 |
| buffer the writes of a record | 400000 | 3.1 | 1.7 | 12.3 | 21.5 | 134.0 |
| commit | 50000 | 48.0 | 46.1 | 100.4 | 155.6 | 1235.9 |

Slowest transactions, in milliseconds, and the second they ended at: 4.0 at 14.1, 4.0 at 0.1, 3.0 at 4.5, 2.9 at 13.5, 2.7 at 13.7, 2.7 at 0.6, 2.6 at 0.1, 2.6 at 0.8, 2.6 at 13.8, 2.6 at 0.0.

| | fill | steady |
|---|---|---|
| seconds | 53.0 | 16.2 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9662 MiB | 1583 MiB |
| written, as Linux sent to the disk | 9665 MiB | 1584 MiB |
| read from the disk | 1898 MiB | 1219 MiB |
| CPU seconds, all threads | 110.8 | 25.2 |
| slowest transaction, milliseconds | 6.5 | 4.0 |

| steady | |
|---|---|
| records a second, elapsed | 24618 |
| records a second, in the engine | 25084 |
| bytes in a record | 912 |
| seconds to settle afterwards | 6.0 |
| CPU seconds to settle | 5.0 |
| written for each byte received, settled | 6.16 |
| files at the end | 22, 796 MiB |
| memory at most | 261 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 79.6 s |
| of that, counted by Linux as waiting for a disk | 5.3 s |
| CPU time, all threads | 143.9 s |
| `nvme2n1`: read, written | 3957, 11847 MiB |
| speed, both ways | 208 MB/s |
| requests | 2278 a second, 89 KiB each |
| busy | 18% of the time |
| queue depth while busy | 2.4 |
