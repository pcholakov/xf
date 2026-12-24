RocksDB, all phases: [("flushed bytes", 1786990126), ("compaction read bytes", 16711438576), ("compaction written bytes", 17409167620), ("write stall microseconds", 0), ("block cache hits", 4642109), ("block cache misses", 555164)]
rocksdb /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/hard-slow-paced-rocksdb.csv statistics=results/ebs/hard-slow-paced-rocksdb.txt records=400000 batch=32 rate=1000 records=100000 random=100

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 97389 | 137.9 | 11.5 | 2490.4 | 4063.2 | 13754.4 |
| begin | 97389 | 0.4 | 0.3 | 1.1 | 4.2 | 407.3 |
| `get` that finds a value | 143465 | 24.3 | 2.0 | 1048.6 | 1376.3 | 3997.4 |
| `get` that finds none | 20536 | 99.2 | 15.9 | 1245.2 | 1900.5 | 3305.4 |
| scan of a prefix | 32020 | 207.5 | 48.1 | 1540.1 | 2424.8 | 4020.1 |
| buffer the writes of a record | 100000 | 2.9 | 1.5 | 13.1 | 27.1 | 41.3 |
| commit | 97389 | 9.6 | 5.2 | 43.0 | 67.6 | 1239.0 |
| record, from arrival to commit | 100000 | 287.4 | 69.6 | 3407.9 | 8388.6 | 25707.6 |

Slowest transactions, in milliseconds, and the second they ended at: 13.8 at 0.0, 12.8 at 0.0, 10.0 at 0.1, 9.6 at 0.1, 9.2 at 0.5, 7.5 at 5.8, 7.1 at 5.6, 7.1 at 0.5, 6.7 at 14.2, 6.7 at 8.7.

| | fill | steady |
|---|---|---|
| seconds | 84.6 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 17235 MiB | 73 MiB |
| written, as Linux sent to the disk | 17239 MiB | 73 MiB |
| read from the disk | 6968 MiB | 565 MiB |
| CPU seconds, all threads | 129.1 | 5.2 |
| slowest transaction, milliseconds | 23.8 | 13.8 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 7448 |
| bytes in a record | 912 |
| seconds to settle afterwards | 12.6 |
| CPU seconds to settle | 6.2 |
| written for each byte received, settled | 12.36 |
| files at the end | 30, 1474 MiB |
| memory at most | 252 MiB |
| calls of merge operators | 2585604 |
| read | 247523 found, 20536 missing, digest 1ddc1e529588b6a2 |
| contents | 8148888 pairs, digest 1f973a000cf7928a |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 214.4 s |
| of that, counted by Linux as waiting for a disk | 40.6 s |
| CPU time, all threads | 144.0 s |
| `nvme1n1`: read, written | 9540, 18359 MiB |
| speed, both ways | 136 MB/s |
| requests | 811 a second, 164 KiB each |
| busy | 43% of the time |
| queue depth while busy | 3.6 |
