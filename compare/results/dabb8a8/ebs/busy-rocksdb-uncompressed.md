RocksDB, all phases: [("flushed bytes", 1943348606), ("compaction read bytes", 18691313236), ("compaction written bytes", 19519010294), ("write stall microseconds", 53576), ("block cache hits", 5353650), ("block cache misses", 726698)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/busy-rocksdb-uncompressed.csv statistics=results/ebs/busy-rocksdb-uncompressed.txt records=400000 compression=0 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 1085.8 | 254.0 | 6422.5 | 11272.2 | 19504.6 |
| begin | 50000 | 0.5 | 0.4 | 1.2 | 5.5 | 39.2 |
| `get` that finds a value | 573967 | 25.1 | 1.5 | 1015.8 | 1310.7 | 3499.7 |
| `get` that finds none | 82025 | 113.9 | 16.4 | 1179.6 | 1802.2 | 2751.9 |
| scan of a prefix | 127988 | 206.0 | 24.6 | 1441.8 | 2293.8 | 5861.0 |
| buffer the writes of a record | 400000 | 3.4 | 1.8 | 15.1 | 26.6 | 192.5 |
| commit | 50000 | 55.7 | 53.2 | 114.7 | 180.2 | 1291.7 |

Slowest transactions, in milliseconds, and the second they ended at: 19.5 at 0.3, 19.3 at 0.9, 17.5 at 0.5, 16.5 at 1.1, 16.4 at 0.9, 16.0 at 48.3, 15.8 at 2.7, 14.8 at 0.1, 14.4 at 19.2, 14.4 at 0.2.

| | fill | steady |
|---|---|---|
| seconds | 76.4 | 54.7 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 18222 MiB | 2244 MiB |
| written, as Linux sent to the disk | 18227 MiB | 2244 MiB |
| read from the disk | 6948 MiB | 3810 MiB |
| CPU seconds, all threads | 95.6 | 21.4 |
| slowest transaction, milliseconds | 25.1 | 19.5 |

| steady | |
|---|---|
| records a second, elapsed | 7316 |
| records a second, in the engine | 7368 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.46 |
| files at the end | 1594 MiB |
| memory at most | 241 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 143.7 s |
| of that, counted by Linux as waiting for a disk | 52.7 s |
| CPU time, all threads | 120.3 s |
| `nvme1n1`: read, written | 11752, 20526 MiB |
| speed, both ways | 236 MB/s |
| requests | 1547 a second, 149 KiB each |
| busy | 76% of the time |
| queue depth while busy | 3.6 |
