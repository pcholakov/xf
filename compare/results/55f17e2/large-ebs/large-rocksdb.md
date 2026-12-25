RocksDB, all phases: [("flushed bytes", 11131672734), ("compaction read bytes", 234812046094), ("compaction written bytes", 235552702045), ("write stall microseconds", 0), ("block cache hits", 52326388), ("block cache misses", 15485207)]
rocksdb /mnt/ebs/xf-v4/store retained=2000000 timeline=results/ebs/large-rocksdb.csv batch=2 records=4000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 2000000 | 834.0 | 32.8 | 6553.6 | 9961.5 | 50505.3 |
| begin | 2000000 | 0.4 | 0.2 | 1.2 | 1.9 | 118.2 |
| `get` that finds a value | 5760005 | 94.6 | 2.2 | 1146.9 | 2097.2 | 10921.6 |
| `get` that finds none | 799989 | 393.3 | 41.0 | 1671.2 | 3473.4 | 9270.4 |
| scan of a prefix | 1279968 | 584.2 | 770.0 | 1966.1 | 3866.6 | 41924.4 |
| buffer the writes of a record | 4000000 | 4.0 | 1.9 | 16.4 | 29.2 | 509.6 |
| commit | 2000000 | 22.2 | 16.4 | 69.6 | 90.1 | 2057.1 |

Slowest transactions, in milliseconds, and the second they ended at: 50.5 at 498.9, 42.6 at 168.7, 41.8 at 39.8, 35.3 at 677.8, 17.8 at 640.2, 17.3 at 182.4, 17.2 at 514.8, 16.9 at 879.0, 16.5 at 181.0, 16.1 at 1667.3.

| | fill | steady |
|---|---|---|
| seconds | 2611.8 | 1674.5 |
| received, keys and values | 39727 MiB | 3479 MiB |
| written, as the program asked | 202955 MiB | 32327 MiB |
| written, as Linux sent to the disk | 202999 MiB | 32333 MiB |
| read from the disk | 214993 MiB | 84926 MiB |
| CPU seconds, all threads | 2690.4 | 636.8 |
| slowest transaction, milliseconds | 48.6 | 50.5 |

| steady | |
|---|---|
| records a second, elapsed | 2389 |
| records a second, in the engine | 2398 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.1 |
| CPU seconds to settle | 0.1 |
| written for each byte received, settled | 9.29 |
| files at the end | 145, 7720 MiB |
| memory at most | 314 MiB |
| calls of merge operators | 28780490 |
| read | 9919887 found, 799989 missing, digest d21dc83d62402f07 |
| contents | 78401727 pairs, digest 4a9bd151585dbfd8 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 4386.9 s |
| of that, counted by Linux as waiting for a disk | 1876.3 s |
| CPU time, all threads | 3362.3 s |
| `nvme1n1`: read, written | 307297, 235921 MiB |
| speed, both ways | 130 MB/s |
| requests | 1389 a second, 91 KiB each |
| busy | 83% of the time |
| queue depth while busy | 2.1 |
