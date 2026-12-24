RocksDB, all phases: [("flushed bytes", 1113713558), ("compaction read bytes", 11292918925), ("compaction written bytes", 11660609531), ("write stall microseconds", 0), ("block cache hits", 4552118), ("block cache misses", 762206)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-after/ebs/follower-rocksdb.csv statistics=results-after/ebs/follower-rocksdb.txt records=400000 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 9209.8 | 7209.0 | 41943.0 | 77594.6 | 98177.6 |
| begin | 3125 | 1.6 | 1.4 | 6.3 | 9.7 | 20.3 |
| `get` that finds a value | 573967 | 10.3 | 1.4 | 48.1 | 1081.3 | 4264.6 |
| `get` that finds none | 82025 | 46.5 | 18.4 | 1015.8 | 1278.0 | 2263.5 |
| scan of a prefix | 127988 | 119.5 | 27.6 | 1114.1 | 1867.8 | 3489.3 |
| buffer the writes of a record | 400000 | 4.1 | 2.1 | 19.5 | 28.7 | 616.6 |
| commit | 3125 | 673.2 | 671.7 | 901.1 | 1638.4 | 1698.0 |

Slowest transactions, in milliseconds, and the second they ended at: 98.2 at 22.5, 90.8 at 22.1, 87.6 at 0.1, 77.0 at 22.3, 76.9 at 22.0, 71.8 at 23.3, 69.4 at 22.6, 64.8 at 22.3, 64.1 at 22.2, 60.3 at 23.0.

| | fill | steady |
|---|---|---|
| seconds | 70.0 | 29.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10311 MiB | 1531 MiB |
| written, as Linux sent to the disk | 10314 MiB | 1531 MiB |
| read from the disk | 2215 MiB | 1268 MiB |
| CPU seconds, all threads | 114.9 | 25.9 |
| slowest transaction, milliseconds | 18.9 | 98.2 |

| steady | |
|---|---|
| records a second, elapsed | 13801 |
| records a second, in the engine | 13898 |
| bytes in a record | 912 |
| seconds to settle afterwards | 5.9 |
| written for each byte received, settled | 5.39 |
| files at the end | 792 MiB |
| memory at most | 269 MiB |
| calls of merge operators | 2800090 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 111.4 s |
| of that, counted by Linux as waiting for a disk | 23.4 s |
| CPU time, all threads | 147.1 s |
| `nvme1n1`: read, written | 4142, 12228 MiB |
| speed, both ways | 154 MB/s |
| requests | 938 a second, 160 KiB each |
| busy | 55% of the time |
| queue depth while busy | 3.3 |
