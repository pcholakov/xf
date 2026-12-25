RocksDB, all phases: [("flushed bytes", 4932192234), ("compaction read bytes", 89350462831), ("compaction written bytes", 89835692097), ("write stall microseconds", 0), ("block cache hits", 27641034), ("block cache misses", 5478830)]
rocksdb /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/long-hard-rocksdb.csv statistics=results/nvme/long-hard-rocksdb.txt records=8000000 batch=2 random=100

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4000000 | 129.7 | 23.0 | 1146.9 | 1802.2 | 4139.4 |
| begin | 4000000 | 0.2 | 0.2 | 1.0 | 1.4 | 489.3 |
| `get` that finds a value | 11506971 | 10.0 | 1.5 | 213.0 | 442.4 | 1125.0 |
| `get` that finds none | 1613036 | 47.4 | 16.9 | 409.6 | 573.4 | 1611.0 |
| scan of a prefix | 2560008 | 96.7 | 77.8 | 491.5 | 770.0 | 2350.0 |
| buffer the writes of a record | 8000000 | 2.9 | 1.5 | 12.8 | 22.5 | 228.8 |
| commit | 4000000 | 14.1 | 11.5 | 47.1 | 63.5 | 1580.4 |

Slowest transactions, in milliseconds, and the second they ended at: 4.1 at 293.3, 4.0 at 143.3, 4.0 at 485.2, 4.0 at 365.2, 3.8 at 293.4, 3.7 at 122.9, 3.7 at 100.1, 3.6 at 90.0, 3.6 at 100.0, 3.6 at 109.9.

| | fill | steady |
|---|---|---|
| seconds | 60.7 | 526.9 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 16721 MiB | 71408 MiB |
| written, as Linux sent to the disk | 16725 MiB | 71419 MiB |
| read from the disk | 6837 MiB | 118684 MiB |
| CPU seconds, all threads | 126.4 | 734.3 |
| slowest transaction, milliseconds | 7.5 | 4.1 |

| steady | |
|---|---|
| records a second, elapsed | 15183 |
| records a second, in the engine | 15418 |
| bytes in a record | 912 |
| seconds to settle afterwards | 19.8 |
| CPU seconds to settle | 13.5 |
| written for each byte received, settled | 10.59 |
| files at the end | 31, 1481 MiB |
| memory at most | 279 MiB |
| calls of merge operators | 8246660 |
| read | 19826997 found, 1613036 missing, digest cc5fb5db24664927 |
| contents | 8186514 pairs, digest 77fb7136f8f488f6 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 614.8 s |
| of that, counted by Linux as waiting for a disk | 104.4 s |
| CPU time, all threads | 877.7 s |
| `nvme2n1`: read, written | 129159, 90558 MiB |
| speed, both ways | 375 MB/s |
| requests | 4650 a second, 79 KiB each |
| busy | 53% of the time |
| queue depth while busy | 1.9 |
