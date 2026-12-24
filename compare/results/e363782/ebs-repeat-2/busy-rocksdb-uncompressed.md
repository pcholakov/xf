RocksDB, all phases: [("flushed bytes", 1943357628), ("compaction read bytes", 20589772243), ("compaction written bytes", 21414181818), ("write stall microseconds", 122933), ("block cache hits", 5222675), ("block cache misses", 753542)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-long/ebs-repeat-2/busy-rocksdb-uncompressed.csv statistics=results-long/ebs-repeat-2/busy-rocksdb-uncompressed.txt records=400000 compression=0 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 1000.7 | 225.3 | 5505.0 | 9699.3 | 15823.6 |
| begin | 50000 | 0.5 | 0.4 | 1.2 | 5.1 | 23.4 |
| `get` that finds a value | 573967 | 16.0 | 1.5 | 901.1 | 1245.2 | 3725.3 |
| `get` that finds none | 82025 | 81.2 | 16.9 | 1179.6 | 1638.4 | 3199.2 |
| scan of a prefix | 127988 | 234.3 | 24.1 | 1474.6 | 2359.3 | 4160.4 |
| buffer the writes of a record | 400000 | 3.5 | 1.8 | 15.6 | 27.6 | 105.7 |
| commit | 50000 | 56.0 | 53.2 | 114.7 | 180.2 | 1256.0 |

Slowest transactions, in milliseconds, and the second they ended at: 15.8 at 22.9, 15.6 at 22.4, 15.3 at 22.1, 15.2 at 22.2, 14.8 at 22.1, 14.7 at 23.0, 14.2 at 49.0, 14.2 at 25.3, 14.1 at 49.0, 13.7 at 23.7.

| | fill | steady |
|---|---|---|
| seconds | 82.5 | 50.4 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 18609 MiB | 2522 MiB |
| written, as Linux sent to the disk | 18613 MiB | 2522 MiB |
| read from the disk | 7228 MiB | 3802 MiB |
| CPU seconds, all threads | 98.4 | 21.6 |
| slowest transaction, milliseconds | 33.0 | 15.8 |

| steady | |
|---|---|
| records a second, elapsed | 7932 |
| records a second, in the engine | 7994 |
| bytes in a record | 912 |
| seconds to settle afterwards | 12.7 |
| CPU seconds to settle | 3.4 |
| written for each byte received, settled | 10.55 |
| files at the end | 1561 MiB |
| memory at most | 243 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 163.2 s |
| of that, counted by Linux as waiting for a disk | 65.9 s |
| CPU time, all threads | 126.9 s |
| `nvme1n1`: read, written | 13416, 22336 MiB |
| speed, both ways | 230 MB/s |
| requests | 1469 a second, 153 KiB each |
| busy | 77% of the time |
| queue depth while busy | 3.4 |
