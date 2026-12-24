RocksDB, all phases: [("flushed bytes", 1943353523), ("compaction read bytes", 19217238364), ("compaction written bytes", 20034452178), ("write stall microseconds", 117792), ("block cache hits", 5357229), ("block cache misses", 730476)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-long/ebs-repeat-1/busy-rocksdb-uncompressed.csv statistics=results-long/ebs-repeat-1/busy-rocksdb-uncompressed.txt records=400000 compression=0 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 1222.9 | 360.4 | 6946.8 | 12320.8 | 21418.7 |
| begin | 50000 | 0.6 | 0.6 | 1.3 | 5.5 | 23.4 |
| `get` that finds a value | 573967 | 31.8 | 1.5 | 1048.6 | 1376.3 | 5343.3 |
| `get` that finds none | 82025 | 140.7 | 16.9 | 1245.2 | 1933.3 | 5321.4 |
| scan of a prefix | 127988 | 211.2 | 25.1 | 1441.8 | 2359.3 | 5115.9 |
| buffer the writes of a record | 400000 | 3.6 | 1.8 | 15.4 | 27.1 | 120.4 |
| commit | 50000 | 57.9 | 55.3 | 118.8 | 180.2 | 1311.4 |

Slowest transactions, in milliseconds, and the second they ended at: 21.4 at 48.5, 20.3 at 48.7, 20.3 at 0.5, 19.4 at 0.3, 19.0 at 48.9, 18.7 at 0.9, 18.2 at 0.9, 17.1 at 2.7, 16.6 at 1.2, 16.1 at 0.7.

| | fill | steady |
|---|---|---|
| seconds | 73.8 | 61.5 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 17299 MiB | 3075 MiB |
| written, as Linux sent to the disk | 17303 MiB | 3076 MiB |
| read from the disk | 6437 MiB | 4812 MiB |
| CPU seconds, all threads | 93.7 | 24.4 |
| slowest transaction, milliseconds | 37.3 | 21.4 |

| steady | |
|---|---|
| records a second, elapsed | 6499 |
| records a second, in the engine | 6542 |
| bytes in a record | 912 |
| seconds to settle afterwards | 6.6 |
| CPU seconds to settle | 2.1 |
| written for each byte received, settled | 10.53 |
| files at the end | 1563 MiB |
| memory at most | 241 MiB |
| calls of merge operators | 2800095 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 158.5 s |
| of that, counted by Linux as waiting for a disk | 66.6 s |
| CPU time, all threads | 123.7 s |
| `nvme1n1`: read, written | 13101, 21019 MiB |
| speed, both ways | 226 MB/s |
| requests | 1507 a second, 146 KiB each |
| busy | 78% of the time |
| queue depth while busy | 3.4 |
