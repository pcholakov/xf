RocksDB, all phases: [("flushed bytes", 1943247823), ("compaction read bytes", 18484400653), ("compaction written bytes", 19245809328), ("write stall microseconds", 111164), ("block cache hits", 5283697), ("block cache misses", 719020)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-long/ebs-repeat-1/follower-rocksdb-uncompressed.csv statistics=results-long/ebs-repeat-1/follower-rocksdb-uncompressed.txt records=400000 compression=0 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 15420.3 | 13369.3 | 46137.3 | 85983.2 | 117738.5 |
| begin | 3125 | 1.8 | 1.5 | 6.9 | 16.9 | 391.0 |
| `get` that finds a value | 573967 | 17.1 | 1.5 | 950.3 | 1245.2 | 5445.8 |
| `get` that finds none | 82025 | 79.6 | 15.9 | 1179.6 | 1671.2 | 4159.1 |
| scan of a prefix | 127988 | 218.1 | 24.6 | 1441.8 | 2293.8 | 4361.3 |
| buffer the writes of a record | 400000 | 4.5 | 2.2 | 21.5 | 32.3 | 124.0 |
| commit | 3125 | 682.6 | 688.1 | 966.7 | 1703.9 | 1886.9 |

Slowest transactions, in milliseconds, and the second they ended at: 117.7 at 0.1, 94.7 at 36.8, 90.0 at 37.5, 85.2 at 36.7, 82.3 at 36.9, 74.1 at 37.6, 72.0 at 0.2, 65.2 at 38.0, 63.8 at 37.4, 61.5 at 37.9.

| | fill | steady |
|---|---|---|
| seconds | 73.8 | 48.4 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 17321 MiB | 2568 MiB |
| written, as Linux sent to the disk | 17325 MiB | 2569 MiB |
| read from the disk | 6130 MiB | 3786 MiB |
| CPU seconds, all threads | 93.7 | 21.1 |
| slowest transaction, milliseconds | 29.3 | 117.7 |

| steady | |
|---|---|
| records a second, elapsed | 8266 |
| records a second, in the engine | 8301 |
| bytes in a record | 912 |
| seconds to settle afterwards | 3.7 |
| CPU seconds to settle | 1.1 |
| written for each byte received, settled | 8.31 |
| files at the end | 1572 MiB |
| memory at most | 242 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 141.3 s |
| of that, counted by Linux as waiting for a disk | 53.8 s |
| CPU time, all threads | 119.2 s |
| `nvme1n1`: read, written | 11430, 20265 MiB |
| speed, both ways | 235 MB/s |
| requests | 1515 a second, 152 KiB each |
| busy | 77% of the time |
| queue depth while busy | 3.6 |
