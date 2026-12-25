RocksDB, all phases: [("flushed bytes", 16302822679), ("compaction read bytes", 421944335869), ("compaction written bytes", 419540715584), ("write stall microseconds", 0), ("block cache hits", 115166521), ("block cache misses", 32925649)]
rocksdb /mnt/nvme/xf-v4/store retained=2000000 timeline=results/nvme/large-turnover-rocksdb.csv batch=2 records=25000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12500000 | 277.2 | 28.2 | 2228.2 | 3342.3 | 6350.1 |
| begin | 12500000 | 0.3 | 0.2 | 1.1 | 1.8 | 522.6 |
| `get` that finds a value | 35999996 | 28.9 | 1.8 | 417.8 | 557.1 | 1818.4 |
| `get` that finds none | 4999993 | 120.9 | 41.0 | 499.7 | 704.5 | 2187.4 |
| scan of a prefix | 8000004 | 188.8 | 192.5 | 589.8 | 852.0 | 4687.3 |
| buffer the writes of a record | 25000000 | 3.4 | 1.8 | 14.8 | 26.1 | 223.0 |
| commit | 12500000 | 17.6 | 13.8 | 57.3 | 75.8 | 1906.4 |

Slowest transactions, in milliseconds, and the second they ended at: 6.4 at 3037.9, 6.3 at 3409.4, 6.1 at 2382.2, 6.0 at 2255.0, 6.0 at 2885.7, 6.0 at 622.2, 5.9 at 1658.8, 5.8 at 1084.5, 5.8 at 3054.4, 5.8 at 2300.8.

| | fill | steady |
|---|---|---|
| seconds | 1344.4 | 3496.9 |
| received, keys and values | 39727 MiB | 21746 MiB |
| written, as the program asked | 199342 MiB | 216342 MiB |
| written, as Linux sent to the disk | 199387 MiB | 216378 MiB |
| read from the disk | 211364 MiB | 576591 MiB |
| CPU seconds, all threads | 2588.6 | 3707.7 |
| slowest transaction, milliseconds | 18.2 | 6.4 |

| steady | |
|---|---|
| records a second, elapsed | 7149 |
| records a second, in the engine | 7214 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.1 |
| CPU seconds to settle | 0.1 |
| written for each byte received, settled | 9.95 |
| files at the end | 171, 7972 MiB |
| memory at most | 347 MiB |
| calls of merge operators | 43900538 |
| read | 62000002 found, 4999993 missing, digest 642a19acd44dacef |
| contents | 78401583 pairs, digest 3832bb5f3e5af729 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 4904.8 s |
| of that, counted by Linux as waiting for a disk | 1030.7 s |
| CPU time, all threads | 6330.3 s |
| `nvme2n1`: read, written | 795635, 416726 MiB |
| speed, both ways | 259 MB/s |
| requests | 4540 a second, 56 KiB each |
| busy | 63% of the time |
| queue depth while busy | 1.4 |
