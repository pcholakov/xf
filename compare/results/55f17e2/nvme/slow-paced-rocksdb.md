RocksDB, all phases: [("flushed bytes", 1039945697), ("compaction read bytes", 10066867391), ("compaction written bytes", 10463617045), ("write stall microseconds", 0), ("block cache hits", 3923943), ("block cache misses", 577020)]
rocksdb /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/slow-paced-rocksdb.csv statistics=results/nvme/slow-paced-rocksdb.txt records=400000 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 100000 | 72.2 | 32.3 | 589.8 | 753.7 | 1570.0 |
| begin | 100000 | 2.1 | 2.2 | 3.1 | 8.7 | 338.0 |
| `get` that finds a value | 143465 | 13.5 | 9.2 | 188.4 | 344.1 | 728.8 |
| `get` that finds none | 20536 | 45.1 | 26.6 | 303.1 | 401.4 | 637.2 |
| scan of a prefix | 32020 | 59.8 | 51.2 | 303.1 | 409.6 | 729.6 |
| buffer the writes of a record | 100000 | 5.1 | 4.1 | 12.5 | 14.1 | 29.7 |
| commit | 100000 | 17.3 | 13.8 | 39.9 | 48.1 | 1187.9 |
| record, from arrival to commit | 100000 | 137.5 | 98.3 | 655.4 | 835.6 | 1643.0 |

Slowest transactions, in milliseconds, and the second they ended at: 1.6 at 70.5, 1.5 at 8.8, 1.3 at 0.0, 1.2 at 35.3, 1.2 at 0.0, 1.1 at 52.9, 1.1 at 88.2, 1.1 at 93.5, 1.1 at 17.6, 1.1 at 26.5.

| | fill | steady |
|---|---|---|
| seconds | 56.0 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 10045 MiB | 925 MiB |
| written, as Linux sent to the disk | 10048 MiB | 925 MiB |
| read from the disk | 2058 MiB | 630 MiB |
| CPU seconds, all threads | 113.2 | 14.7 |
| slowest transaction, milliseconds | 9.7 | 1.6 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 13852 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.1 |
| CPU seconds to settle | 0.1 |
| written for each byte received, settled | 10.67 |
| files at the end | 21, 783 MiB |
| memory at most | 276 MiB |
| calls of merge operators | 2585604 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 160.8 s |
| of that, counted by Linux as waiting for a disk | 5.1 s |
| CPU time, all threads | 130.8 s |
| `nvme2n1`: read, written | 3188, 11012 MiB |
| speed, both ways | 93 MB/s |
| requests | 951 a second, 95 KiB each |
| busy | 7% of the time |
| queue depth while busy | 2.8 |
