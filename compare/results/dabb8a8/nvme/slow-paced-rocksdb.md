RocksDB, all phases: [("flushed bytes", 1039937389), ("compaction read bytes", 10259152900), ("compaction written bytes", 10664510440), ("write stall microseconds", 0), ("block cache hits", 3978719), ("block cache misses", 581869)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/slow-paced-rocksdb.csv statistics=results/nvme/slow-paced-rocksdb.txt records=400000 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 100000 | 81.0 | 41.0 | 770.0 | 1114.1 | 1702.1 |
| begin | 100000 | 1.7 | 2.2 | 15.9 | 18.4 | 1035.6 |
| `get` that finds a value | 143465 | 15.6 | 4.7 | 319.5 | 458.8 | 737.7 |
| `get` that finds none | 20536 | 60.6 | 29.7 | 434.2 | 540.7 | 830.9 |
| scan of a prefix | 32020 | 68.7 | 50.2 | 417.8 | 622.6 | 870.9 |
| buffer the writes of a record | 100000 | 5.6 | 4.2 | 23.0 | 25.6 | 106.5 |
| commit | 100000 | 16.9 | 14.1 | 41.0 | 51.2 | 1150.3 |
| record, from arrival to commit | 100000 | 164.0 | 127.0 | 868.4 | 1179.6 | 1814.4 |

Slowest transactions, in milliseconds, and the second they ended at: 1.7 at 8.8, 1.6 at 91.2, 1.5 at 0.8, 1.4 at 95.9, 1.4 at 2.4, 1.4 at 0.0, 1.4 at 0.0, 1.4 at 97.8, 1.4 at 14.1, 1.4 at 96.4.

| | fill | steady |
|---|---|---|
| seconds | 55.7 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 10217 MiB | 945 MiB |
| written, as Linux sent to the disk | 10220 MiB | 945 MiB |
| read from the disk | 2133 MiB | 623 MiB |
| CPU seconds, all threads | 114.1 | 15.1 |
| slowest transaction, milliseconds | 6.1 | 1.7 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 12350 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 10.89 |
| files at the end | 783 MiB |
| memory at most | 262 MiB |
| calls of merge operators | 2585604 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 160.5 s |
| of that, counted by Linux as waiting for a disk | 5.8 s |
| CPU time, all threads | 132.1 s |
| `nvme2n1`: read, written | 3280, 11204 MiB |
| speed, both ways | 95 MB/s |
| requests | 975 a second, 95 KiB each |
| busy | 8% of the time |
| queue depth while busy | 2.4 |
