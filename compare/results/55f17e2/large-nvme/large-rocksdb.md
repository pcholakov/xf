RocksDB, all phases: [("flushed bytes", 12609097171), ("compaction read bytes", 289600502576), ("compaction written bytes", 289599399989), ("write stall microseconds", 0), ("block cache hits", 70749581), ("block cache misses", 20482440)]
rocksdb /mnt/nvme/xf-v4/store retained=2000000 timeline=results/nvme/large-rocksdb.csv batch=2 records=10000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 5000000 | 283.6 | 28.2 | 2293.8 | 3407.9 | 8288.3 |
| begin | 5000000 | 0.3 | 0.2 | 1.1 | 1.9 | 694.4 |
| `get` that finds a value | 14399988 | 29.6 | 1.8 | 426.0 | 573.4 | 1505.5 |
| `get` that finds none | 1999996 | 121.3 | 38.9 | 507.9 | 720.9 | 1953.3 |
| scan of a prefix | 3199964 | 195.0 | 196.6 | 606.2 | 868.4 | 3906.7 |
| buffer the writes of a record | 10000000 | 3.5 | 1.8 | 14.8 | 26.6 | 334.3 |
| commit | 5000000 | 17.9 | 14.1 | 58.4 | 77.8 | 1994.3 |

Slowest transactions, in milliseconds, and the second they ended at: 8.3 at 742.3, 5.9 at 1301.6, 5.8 at 638.6, 5.6 at 1257.4, 5.6 at 353.3, 5.6 at 661.0, 5.6 at 660.9, 5.5 at 1391.8, 5.5 at 644.5, 5.5 at 574.1.

| | fill | steady |
|---|---|---|
| seconds | 1357.9 | 1430.8 |
| received, keys and values | 39727 MiB | 8698 MiB |
| written, as the program asked | 201282 MiB | 86746 MiB |
| written, as Linux sent to the disk | 201326 MiB | 86760 MiB |
| read from the disk | 217296 MiB | 230962 MiB |
| CPU seconds, all threads | 2570.1 | 1497.0 |
| slowest transaction, milliseconds | 22.2 | 8.3 |

| steady | |
|---|---|
| records a second, elapsed | 6989 |
| records a second, in the engine | 7051 |
| bytes in a record | 912 |
| seconds to settle afterwards | 2.5 |
| CPU seconds to settle | 1.8 |
| written for each byte received, settled | 10.00 |
| files at the end | 150, 7891 MiB |
| memory at most | 337 MiB |
| calls of merge operators | 33100483 |
| read | 24799878 found, 1999996 missing, digest e73cd78797c6af2c |
| contents | 78401809 pairs, digest 2fe77f7745cb8bf8 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 2860.9 s |
| of that, counted by Linux as waiting for a disk | 552.8 s |
| CPU time, all threads | 4104.5 s |
| `nvme2n1`: read, written | 456189, 288969 MiB |
| speed, both ways | 273 MB/s |
| requests | 4495 a second, 59 KiB each |
| busy | 62% of the time |
| queue depth while busy | 1.5 |
