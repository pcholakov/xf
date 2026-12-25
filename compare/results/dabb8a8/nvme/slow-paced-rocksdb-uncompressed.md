RocksDB, all phases: [("flushed bytes", 1820106353), ("compaction read bytes", 17432821123), ("compaction written bytes", 18252849904), ("write stall microseconds", 8836), ("block cache hits", 4418839), ("block cache misses", 562295)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/slow-paced-rocksdb-uncompressed.csv statistics=results/nvme/slow-paced-rocksdb-uncompressed.txt records=400000 compression=0 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 100000 | 41.3 | 10.5 | 475.1 | 884.7 | 1766.8 |
| begin | 100000 | 0.4 | 0.3 | 0.7 | 3.6 | 445.2 |
| `get` that finds a value | 143465 | 5.8 | 2.0 | 45.1 | 204.8 | 682.9 |
| `get` that finds none | 20536 | 24.4 | 15.9 | 196.6 | 360.4 | 807.3 |
| scan of a prefix | 32020 | 54.1 | 21.0 | 360.4 | 557.1 | 917.1 |
| buffer the writes of a record | 100000 | 2.3 | 1.3 | 9.2 | 17.9 | 80.1 |
| commit | 100000 | 8.0 | 5.0 | 27.1 | 43.0 | 1218.2 |
| record, from arrival to commit | 100000 | 96.8 | 67.6 | 540.7 | 950.3 | 1833.6 |

Slowest transactions, in milliseconds, and the second they ended at: 1.8 at 0.0, 1.5 at 0.2, 1.4 at 0.0, 1.3 at 4.9, 1.3 at 3.3, 1.3 at 0.2, 1.3 at 57.4, 1.3 at 0.4, 1.3 at 35.3, 1.2 at 0.2.

| | fill | steady |
|---|---|---|
| seconds | 55.2 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 18225 MiB | 76 MiB |
| written, as Linux sent to the disk | 18230 MiB | 76 MiB |
| read from the disk | 6642 MiB | 559 MiB |
| CPU seconds, all threads | 94.7 | 3.6 |
| slowest transaction, milliseconds | 11.1 | 1.8 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 24194 |
| bytes in a record | 912 |
| seconds to settle afterwards | 4.0 |
| written for each byte received, settled | 10.58 |
| files at the end | 1528 MiB |
| memory at most | 249 MiB |
| calls of merge operators | 2585604 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 165.9 s |
| of that, counted by Linux as waiting for a disk | 7.8 s |
| CPU time, all threads | 103.8 s |
| `nvme2n1`: read, written | 9182, 19197 MiB |
| speed, both ways | 179 MB/s |
| requests | 1822 a second, 96 KiB each |
| busy | 14% of the time |
| queue depth while busy | 2.8 |
