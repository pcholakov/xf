RocksDB, all phases: [("flushed bytes", 1113713551), ("compaction read bytes", 11285034764), ("compaction written bytes", 11654790401), ("write stall microseconds", 0), ("block cache hits", 4826856), ("block cache misses", 759989)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-long/ebs-repeat-1/follower-rocksdb.csv statistics=results-long/ebs-repeat-1/follower-rocksdb.txt records=400000 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 9771.2 | 7733.2 | 41943.0 | 63963.1 | 109823.4 |
| begin | 3125 | 1.8 | 1.5 | 6.3 | 15.6 | 324.9 |
| `get` that finds a value | 573967 | 10.2 | 1.4 | 49.2 | 1081.3 | 3849.7 |
| `get` that finds none | 82025 | 52.8 | 18.4 | 1032.2 | 1245.2 | 2646.8 |
| scan of a prefix | 127988 | 129.4 | 28.7 | 1146.9 | 1998.8 | 5739.2 |
| buffer the writes of a record | 400000 | 4.2 | 2.1 | 20.0 | 29.2 | 123.0 |
| commit | 3125 | 676.6 | 688.1 | 917.5 | 1667.0 | 1667.0 |

Slowest transactions, in milliseconds, and the second they ended at: 109.8 at 0.1, 64.9 at 0.2, 63.2 at 24.7, 63.0 at 25.2, 62.3 at 24.9, 60.6 at 26.3, 58.0 at 24.8, 56.9 at 25.8, 55.4 at 0.3, 55.1 at 25.0.

| | fill | steady |
|---|---|---|
| seconds | 60.0 | 30.7 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10099 MiB | 1409 MiB |
| written, as Linux sent to the disk | 10102 MiB | 1410 MiB |
| read from the disk | 1545 MiB | 1022 MiB |
| CPU seconds, all threads | 111.7 | 25.1 |
| slowest transaction, milliseconds | 36.3 | 109.8 |

| steady | |
|---|---|
| records a second, elapsed | 13012 |
| records a second, in the engine | 13100 |
| bytes in a record | 912 |
| seconds to settle afterwards | 11.1 |
| CPU seconds to settle | 6.0 |
| written for each byte received, settled | 5.98 |
| files at the end | 788 MiB |
| memory at most | 264 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 108.1 s |
| of that, counted by Linux as waiting for a disk | 24.3 s |
| CPU time, all threads | 145.7 s |
| `nvme1n1`: read, written | 3536, 12222 MiB |
| speed, both ways | 153 MB/s |
| requests | 934 a second, 160 KiB each |
| busy | 55% of the time |
| queue depth while busy | 3.4 |
