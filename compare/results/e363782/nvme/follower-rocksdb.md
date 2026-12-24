RocksDB, all phases: [("flushed bytes", 1113713560), ("compaction read bytes", 10888095225), ("compaction written bytes", 11309149905), ("write stall microseconds", 0), ("block cache hits", 4740728), ("block cache misses", 744339)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results-after/nvme/follower-rocksdb.csv statistics=results-after/nvme/follower-rocksdb.txt records=400000 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 5123.7 | 4718.6 | 12845.1 | 20971.5 | 25172.1 |
| begin | 3125 | 1.6 | 1.3 | 6.5 | 14.1 | 235.4 |
| `get` that finds a value | 573967 | 5.6 | 1.3 | 50.2 | 344.1 | 923.7 |
| `get` that finds none | 82025 | 22.4 | 17.4 | 192.5 | 417.8 | 754.1 |
| scan of a prefix | 127988 | 57.5 | 27.6 | 393.2 | 557.1 | 1877.2 |
| buffer the writes of a record | 400000 | 3.9 | 2.0 | 16.1 | 24.1 | 106.3 |
| commit | 3125 | 651.0 | 655.4 | 868.4 | 1572.9 | 1622.8 |

Slowest transactions, in milliseconds, and the second they ended at: 25.2 at 11.6, 22.0 at 11.6, 20.9 at 11.7, 20.5 at 11.8, 20.1 at 11.6, 18.9 at 11.7, 18.7 at 12.4, 17.9 at 11.8, 17.8 at 11.6, 17.4 at 11.9.

| | fill | steady |
|---|---|---|
| seconds | 53.3 | 16.2 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9900 MiB | 1623 MiB |
| written, as Linux sent to the disk | 9903 MiB | 1624 MiB |
| read from the disk | 1929 MiB | 1489 MiB |
| CPU seconds, all threads | 109.2 | 25.2 |
| slowest transaction, milliseconds | 5.8 | 25.2 |

| steady | |
|---|---|
| records a second, elapsed | 24680 |
| records a second, in the engine | 24982 |
| bytes in a record | 912 |
| seconds to settle afterwards | 3.8 |
| written for each byte received, settled | 5.61 |
| files at the end | 804 MiB |
| memory at most | 268 MiB |
| calls of merge operators | 2800092 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 77.5 s |
| of that, counted by Linux as waiting for a disk | 5.5 s |
| CPU time, all threads | 140.4 s |
| `nvme2n1`: read, written | 4064, 11891 MiB |
| speed, both ways | 216 MB/s |
| requests | 2376 a second, 89 KiB each |
| busy | 18% of the time |
| queue depth while busy | 2.4 |
