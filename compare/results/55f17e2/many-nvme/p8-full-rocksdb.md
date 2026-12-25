RocksDB, all phases: [("flushed bytes", 12081795786), ("compaction read bytes", 141249720671), ("compaction written bytes", 144960692598), ("write stall microseconds", 0), ("block cache hits", 67135506), ("block cache misses", 13436681)]
rocksdb /mnt/nvme/xf-v4/store partitions=8 retained=200000 timeline=results/nvme/p8-full-rocksdb.csv batch=2 records=2000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 8000000 | 379.0 | 376.8 | 1114.1 | 1638.4 | 5281.7 |
| begin | 8000000 | 1.3 | 1.1 | 2.8 | 16.9 | 1371.8 |
| `get` that finds a value | 22980792 | 8.9 | 2.9 | 61.4 | 335.9 | 3838.0 |
| `get` that finds none | 3259249 | 32.6 | 26.1 | 188.4 | 475.1 | 2732.7 |
| scan of a prefix | 5120060 | 57.7 | 50.2 | 401.4 | 557.1 | 3362.3 |
| buffer the writes of a record | 16000000 | 4.6 | 3.5 | 17.4 | 28.2 | 1268.8 |
| commit | 8000000 | 292.9 | 303.1 | 753.7 | 966.7 | 4303.8 |

Slowest transactions, in milliseconds, and the second they ended at: 5.3 at 194.4, 4.6 at 231.5, 4.3 at 256.1, 3.9 at 380.4, 3.7 at 376.1, 3.6 at 381.1, 3.5 at 300.8, 3.4 at 380.5, 3.3 at 185.2, 3.3 at 384.0.

| | fill | steady |
|---|---|---|
| seconds | 212.4 | 385.6 |
| received, keys and values | 31786 MiB | 13917 MiB |
| written, as the program asked | 76343 MiB | 71231 MiB |
| written, as Linux sent to the disk | 76368 MiB | 71246 MiB |
| read from the disk | 3368 MiB | 20512 MiB |
| CPU seconds, all threads | 1205.4 | 1608.5 |
| slowest transaction, milliseconds | 17.9 | 5.3 |

| steady | |
|---|---|
| records a second, elapsed | 41494 |
| records a second, in the engine | 42212 |
| bytes in a record | 912 |
| seconds to settle afterwards | 19.1 |
| CPU seconds to settle | 17.2 |
| written for each byte received, settled | 5.28 |
| files at the end | 143, 6450 MiB |
| memory at most | 1115 MiB |
| calls of merge operators | 31560429 |
| read | 39620910 found, 3259249 missing, digest b23aef7ecdd129d6 |
| contents | 65358898 pairs, digest caf940c6e3379c8c |

| | |
|---|---|
| memory limit, and most used | 8G, 8192 MiB |
| time | 645.8 s |
| of that, counted by Linux as waiting for a disk | 17.9 s |
| CPU time, all threads | 2852.5 s |
| `nvme2n1`: read, written | 26510, 150346 MiB |
| speed, both ways | 287 MB/s |
| requests | 2828 a second, 99 KiB each |
| busy | 18% of the time |
| queue depth while busy | 3.6 |
