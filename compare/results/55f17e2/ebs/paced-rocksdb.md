RocksDB, all phases: [("flushed bytes", 1113774860), ("compaction read bytes", 12010188444), ("compaction written bytes", 12408022801), ("write stall microseconds", 0), ("block cache hits", 4765054), ("block cache misses", 780088)]
rocksdb /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/paced-rocksdb.csv statistics=results/ebs/paced-rocksdb.txt records=400000 batch=32 rate=4000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 293184 | 136.5 | 10.8 | 2228.2 | 7077.9 | 21767.5 |
| begin | 293184 | 0.4 | 0.3 | 1.0 | 3.8 | 366.3 |
| `get` that finds a value | 573967 | 14.7 | 1.8 | 688.1 | 1114.1 | 2222.1 |
| `get` that finds none | 82025 | 81.8 | 22.0 | 1081.3 | 1441.8 | 2743.4 |
| scan of a prefix | 127988 | 160.1 | 38.9 | 1179.6 | 1998.8 | 6859.5 |
| buffer the writes of a record | 400000 | 3.0 | 1.6 | 13.6 | 23.6 | 44.9 |
| commit | 293184 | 10.6 | 4.6 | 75.8 | 213.0 | 1240.6 |
| record, from arrival to commit | 400000 | 1637.9 | 77.8 | 35651.6 | 77594.6 | 88059.6 |

Slowest transactions, in milliseconds, and the second they ended at: 21.8 at 0.5, 20.7 at 70.4, 20.4 at 0.0, 19.1 at 0.1, 19.0 at 0.2, 18.7 at 69.8, 18.2 at 0.6, 16.4 at 30.7, 15.9 at 0.5, 15.9 at 0.6.

| | fill | steady |
|---|---|---|
| seconds | 61.8 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10098 MiB | 1979 MiB |
| written, as Linux sent to the disk | 10102 MiB | 1979 MiB |
| read from the disk | 1542 MiB | 1665 MiB |
| CPU seconds, all threads | 115.5 | 33.3 |
| slowest transaction, milliseconds | 28.9 | 21.8 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 9997 |
| bytes in a record | 912 |
| seconds to settle afterwards | 10.7 |
| CPU seconds to settle | 6.8 |
| written for each byte received, settled | 8.05 |
| files at the end | 21, 781 MiB |
| memory at most | 262 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 179.2 s |
| of that, counted by Linux as waiting for a disk | 31.0 s |
| CPU time, all threads | 158.5 s |
| `nvme1n1`: read, written | 4035, 12942 MiB |
| speed, both ways | 99 MB/s |
| requests | 640 a second, 152 KiB each |
| busy | 40% of the time |
| queue depth while busy | 3.1 |
