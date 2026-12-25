RocksDB, all phases: [("flushed bytes", 1113713558), ("compaction read bytes", 11228130441), ("compaction written bytes", 11604111715), ("write stall microseconds", 0), ("block cache hits", 4713309), ("block cache misses", 762055)]
rocksdb /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/follower-rocksdb.csv statistics=results/ebs/follower-rocksdb.txt records=400000 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 8883.9 | 6422.5 | 54526.0 | 94371.8 | 125117.0 |
| begin | 3125 | 1.6 | 1.4 | 6.7 | 15.1 | 16.2 |
| `get` that finds a value | 573967 | 12.1 | 1.4 | 52.2 | 1146.9 | 3954.1 |
| `get` that finds none | 82025 | 47.9 | 20.0 | 1081.3 | 1376.3 | 5407.0 |
| scan of a prefix | 127988 | 101.3 | 27.6 | 1179.6 | 2031.6 | 4885.4 |
| buffer the writes of a record | 400000 | 4.2 | 2.2 | 18.9 | 28.7 | 56.8 |
| commit | 3125 | 715.3 | 720.9 | 1015.8 | 1638.4 | 1792.5 |

Slowest transactions, in milliseconds, and the second they ended at: 125.1 at 0.1, 104.3 at 23.2, 102.7 at 24.0, 93.9 at 23.9, 90.3 at 0.4, 87.8 at 23.1, 86.3 at 0.2, 78.7 at 24.1, 72.9 at 23.5, 71.3 at 24.6.

| | fill | steady |
|---|---|---|
| seconds | 71.3 | 28.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10192 MiB | 1425 MiB |
| written, as Linux sent to the disk | 10195 MiB | 1425 MiB |
| read from the disk | 2058 MiB | 1048 MiB |
| CPU seconds, all threads | 121.4 | 25.8 |
| slowest transaction, milliseconds | 21.1 | 125.1 |

| steady | |
|---|---|
| records a second, elapsed | 14299 |
| records a second, in the engine | 14408 |
| bytes in a record | 912 |
| seconds to settle afterwards | 9.3 |
| CPU seconds to settle | 5.0 |
| written for each byte received, settled | 5.58 |
| files at the end | 22, 788 MiB |
| memory at most | 262 MiB |
| calls of merge operators | 2800094 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 115.1 s |
| of that, counted by Linux as waiting for a disk | 25.6 s |
| CPU time, all threads | 155.0 s |
| `nvme1n1`: read, written | 3963, 12174 MiB |
| speed, both ways | 147 MB/s |
| requests | 879 a second, 163 KiB each |
| busy | 53% of the time |
| queue depth while busy | 3.3 |
