RocksDB, all phases: [("flushed bytes", 1943273512), ("compaction read bytes", 20503811095), ("compaction written bytes", 21348581563), ("write stall microseconds", 155048), ("block cache hits", 5350267), ("block cache misses", 755193)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-long/ebs-repeat-2/follower-rocksdb-uncompressed.csv statistics=results-long/ebs-repeat-2/follower-rocksdb-uncompressed.txt records=400000 compression=0 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 17947.4 | 15990.8 | 56623.1 | 79691.8 | 88132.0 |
| begin | 3125 | 1.6 | 1.4 | 6.3 | 15.4 | 20.8 |
| `get` that finds a value | 573967 | 21.0 | 1.5 | 983.0 | 1278.0 | 3617.1 |
| `get` that finds none | 82025 | 94.9 | 16.9 | 1179.6 | 1802.2 | 4885.2 |
| scan of a prefix | 127988 | 252.2 | 26.1 | 1540.1 | 2359.3 | 5016.0 |
| buffer the writes of a record | 400000 | 4.6 | 2.2 | 21.5 | 32.8 | 384.9 |
| commit | 3125 | 691.9 | 688.1 | 966.7 | 1671.2 | 1775.2 |

Slowest transactions, in milliseconds, and the second they ended at: 88.1 at 0.3, 84.0 at 51.9, 82.9 at 35.9, 79.5 at 35.1, 79.0 at 0.1, 78.4 at 34.9, 75.6 at 34.7, 73.1 at 34.9, 72.9 at 35.3, 72.4 at 51.3.

| | fill | steady |
|---|---|---|
| seconds | 79.8 | 56.3 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 18154 MiB | 2876 MiB |
| written, as Linux sent to the disk | 18158 MiB | 2877 MiB |
| read from the disk | 7168 MiB | 4458 MiB |
| CPU seconds, all threads | 95.7 | 23.5 |
| slowest transaction, milliseconds | 36.1 | 88.1 |

| steady | |
|---|---|
| records a second, elapsed | 7106 |
| records a second, in the engine | 7132 |
| bytes in a record | 912 |
| seconds to settle afterwards | 13.5 |
| CPU seconds to settle | 3.5 |
| written for each byte received, settled | 11.68 |
| files at the end | 1551 MiB |
| memory at most | 242 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 167.5 s |
| of that, counted by Linux as waiting for a disk | 67.4 s |
| CPU time, all threads | 126.1 s |
| `nvme1n1`: read, written | 14048, 22272 MiB |
| speed, both ways | 227 MB/s |
| requests | 1490 a second, 149 KiB each |
| busy | 76% of the time |
| queue depth while busy | 3.4 |
