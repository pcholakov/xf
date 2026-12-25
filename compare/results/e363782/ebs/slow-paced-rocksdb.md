RocksDB, all phases: [("flushed bytes", 1039931142), ("compaction read bytes", 8590732947), ("compaction written bytes", 8978466895), ("write stall microseconds", 0), ("block cache hits", 3933069), ("block cache misses", 541697)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-after/ebs/slow-paced-rocksdb.csv statistics=results-after/ebs/slow-paced-rocksdb.txt records=400000 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 98799 | 93.5 | 10.8 | 1835.0 | 3276.8 | 13468.5 |
| begin | 98799 | 0.4 | 0.3 | 1.0 | 3.7 | 338.2 |
| `get` that finds a value | 143465 | 20.8 | 1.9 | 835.6 | 1146.9 | 7748.2 |
| `get` that finds none | 20536 | 78.4 | 22.5 | 983.0 | 1441.8 | 3149.3 |
| scan of a prefix | 32020 | 110.1 | 32.8 | 1048.6 | 1835.0 | 4557.2 |
| buffer the writes of a record | 100000 | 2.6 | 1.4 | 10.2 | 13.6 | 30.9 |
| commit | 98799 | 8.3 | 5.0 | 34.8 | 48.1 | 1144.6 |
| record, from arrival to commit | 100000 | 191.7 | 67.6 | 2359.3 | 5505.0 | 24426.9 |

Slowest transactions, in milliseconds, and the second they ended at: 13.5 at 0.0, 11.9 at 0.3, 11.5 at 0.0, 11.0 at 0.1, 10.0 at 0.1, 9.8 at 0.1, 7.0 at 0.0, 5.1 at 11.1, 5.1 at 1.5, 5.0 at 10.4.

| | fill | steady |
|---|---|---|
| seconds | 58.2 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 9485 MiB | 45 MiB |
| written, as Linux sent to the disk | 9488 MiB | 45 MiB |
| read from the disk | 1507 MiB | 238 MiB |
| CPU seconds, all threads | 109.1 | 4.5 |
| slowest transaction, milliseconds | 18.0 | 13.5 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 10830 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.2 |
| written for each byte received, settled | 0.82 |
| files at the end | 819 MiB |
| memory at most | 268 MiB |
| calls of merge operators | 2585604 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 163.7 s |
| of that, counted by Linux as waiting for a disk | 12.6 s |
| CPU time, all threads | 116.6 s |
| `nvme1n1`: read, written | 1989, 9595 MiB |
| speed, both ways | 74 MB/s |
| requests | 418 a second, 174 KiB each |
| busy | 24% of the time |
| queue depth while busy | 3.7 |
