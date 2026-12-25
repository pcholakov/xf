RocksDB, all phases: [("flushed bytes", 33257923564), ("compaction read bytes", 389361784551), ("compaction written bytes", 401334835293), ("write stall microseconds", 7001083), ("block cache hits", 195111606), ("block cache misses", 39546680)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-full-noindex-rocksdb.csv indexes=0 batch=2 records=2000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 24000000 | 823.6 | 786.4 | 2359.3 | 4718.6 | 13729.2 |
| begin | 24000000 | 1.3 | 1.1 | 2.8 | 17.9 | 3885.9 |
| `get` that finds a value | 68941437 | 10.1 | 3.5 | 71.7 | 376.8 | 10992.6 |
| `get` that finds none | 9778677 | 37.1 | 28.7 | 213.0 | 688.1 | 10748.7 |
| scan of a prefix | 15360184 | 59.4 | 52.2 | 335.9 | 737.3 | 5272.8 |
| buffer the writes of a record | 48000000 | 4.2 | 3.4 | 14.8 | 25.6 | 3997.7 |
| commit | 24000000 | 731.7 | 704.5 | 2162.7 | 4456.4 | 13712.8 |

Slowest transactions, in milliseconds, and the second they ended at: 10.8 at 282.1, 10.8 at 106.9, 10.7 at 554.9, 10.0 at 109.9, 9.3 at 349.2, 9.2 at 355.0, 9.0 at 462.1, 9.0 at 332.0, 8.9 at 348.8, 8.9 at 759.1.

| | fill | steady |
|---|---|---|
| seconds | 420.6 | 828.8 |
| received, keys and values | 84370 MiB | 36123 MiB |
| written, as the program asked | 210904 MiB | 188945 MiB |
| written, as Linux sent to the disk | 210970 MiB | 188986 MiB |
| read from the disk | 243 MiB | 43696 MiB |
| CPU seconds, all threads | 3631.9 | 5467.0 |
| slowest transaction, milliseconds | 483.4 | 13.7 |

| steady | |
|---|---|
| records a second, elapsed | 57916 |
| records a second, in the engine | 58284 |
| bytes in a record | 789 |
| seconds to settle afterwards | 69.6 |
| CPU seconds to settle | 140.2 |
| written for each byte received, settled | 5.64 |
| files at the end | 333, 18059 MiB |
| memory at most | 3060 MiB |
| calls of merge operators | 0 |
| read | 118861825 found, 9778677 missing, digest 502721cb065cacc3 |
| contents | 165195842 pairs, digest b2d5fd3e39a04ed7 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 1379.5 s |
| of that, counted by Linux as waiting for a disk | 21.2 s |
| CPU time, all threads | 9292.6 s |
| `nvme2n1`: read, written | 49040, 416060 MiB |
| speed, both ways | 354 MB/s |
| requests | 3317 a second, 104 KiB each |
| busy | 16% of the time |
| queue depth while busy | 4.7 |
