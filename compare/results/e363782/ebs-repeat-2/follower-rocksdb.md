RocksDB, all phases: [("flushed bytes", 1113713567), ("compaction read bytes", 10512024302), ("compaction written bytes", 10870951713), ("write stall microseconds", 0), ("block cache hits", 4824873), ("block cache misses", 738182)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-long/ebs-repeat-2/follower-rocksdb.csv statistics=results-long/ebs-repeat-2/follower-rocksdb.txt records=400000 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 9620.0 | 7995.4 | 33030.1 | 47185.9 | 57371.8 |
| begin | 3125 | 1.6 | 1.4 | 6.4 | 9.0 | 17.7 |
| `get` that finds a value | 573967 | 10.7 | 1.4 | 51.2 | 1081.3 | 3000.3 |
| `get` that finds none | 82025 | 57.4 | 18.4 | 1032.2 | 1310.7 | 3216.3 |
| scan of a prefix | 127988 | 120.6 | 28.2 | 1146.9 | 1998.8 | 9332.5 |
| buffer the writes of a record | 400000 | 4.2 | 2.1 | 20.0 | 30.2 | 666.8 |
| commit | 3125 | 666.2 | 671.7 | 950.3 | 1507.3 | 1695.1 |

Slowest transactions, in milliseconds, and the second they ended at: 57.4 at 0.2, 49.5 at 0.1, 49.3 at 0.5, 46.9 at 0.6, 46.2 at 0.0, 45.8 at 21.0, 40.9 at 1.2, 40.5 at 19.8, 40.1 at 0.2, 38.9 at 0.6.

| | fill | steady |
|---|---|---|
| seconds | 58.2 | 30.3 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9623 MiB | 1344 MiB |
| written, as Linux sent to the disk | 9626 MiB | 1344 MiB |
| read from the disk | 1611 MiB | 995 MiB |
| CPU seconds, all threads | 109.9 | 23.4 |
| slowest transaction, milliseconds | 21.7 | 57.4 |

| steady | |
|---|---|
| records a second, elapsed | 13217 |
| records a second, in the engine | 13306 |
| bytes in a record | 912 |
| seconds to settle afterwards | 5.2 |
| CPU seconds to settle | 4.0 |
| written for each byte received, settled | 5.20 |
| files at the end | 801 MiB |
| memory at most | 258 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 101.2 s |
| of that, counted by Linux as waiting for a disk | 21.6 s |
| CPU time, all threads | 140.3 s |
| `nvme1n1`: read, written | 3279, 11474 MiB |
| speed, both ways | 153 MB/s |
| requests | 941 a second, 159 KiB each |
| busy | 55% of the time |
| queue depth while busy | 3.4 |
