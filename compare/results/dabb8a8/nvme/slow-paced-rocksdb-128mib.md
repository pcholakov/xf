RocksDB, all phases: [("flushed bytes", 1034572756), ("compaction read bytes", 8026986775), ("compaction written bytes", 8514147397), ("write stall microseconds", 0), ("block cache hits", 3594954), ("block cache misses", 421889)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/slow-paced-rocksdb-128mib.csv statistics=results/nvme/slow-paced-rocksdb-128mib.txt records=400000 memory=128 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 99992 | 73.9 | 38.9 | 671.7 | 1310.7 | 2075.8 |
| begin | 99992 | 4.3 | 2.4 | 17.4 | 22.0 | 1046.0 |
| `get` that finds a value | 143465 | 13.4 | 8.7 | 188.4 | 385.0 | 784.6 |
| `get` that finds none | 20536 | 45.5 | 15.6 | 368.6 | 466.9 | 834.9 |
| scan of a prefix | 32020 | 59.2 | 29.7 | 368.6 | 466.9 | 1003.8 |
| buffer the writes of a record | 100000 | 4.9 | 4.2 | 14.6 | 20.5 | 1026.2 |
| commit | 99992 | 17.1 | 14.3 | 42.0 | 50.2 | 1569.3 |
| record, from arrival to commit | 100000 | 160.1 | 124.9 | 770.0 | 1409.0 | 2440.3 |

Slowest transactions, in milliseconds, and the second they ended at: 2.1 at 0.3, 2.0 at 0.2, 2.0 at 3.7, 2.0 at 1.9, 1.9 at 14.2, 1.9 at 3.1, 1.9 at 2.1, 1.9 at 1.2, 1.9 at 15.9, 1.9 at 0.4.

| | fill | steady |
|---|---|---|
| seconds | 49.6 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 8241 MiB | 127 MiB |
| written, as Linux sent to the disk | 8243 MiB | 127 MiB |
| read from the disk | 1742 MiB | 284 MiB |
| CPU seconds, all threads | 97.4 | 8.8 |
| slowest transaction, milliseconds | 7.2 | 2.1 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 13531 |
| bytes in a record | 912 |
| seconds to settle afterwards | 6.7 |
| written for each byte received, settled | 9.97 |
| files at the end | 780 MiB |
| memory at most | 304 MiB |
| calls of merge operators | 2585604 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 160.9 s |
| of that, counted by Linux as waiting for a disk | 4.9 s |
| CPU time, all threads | 114.9 s |
| `nvme2n1`: read, written | 2892, 9137 MiB |
| speed, both ways | 78 MB/s |
| requests | 829 a second, 92 KiB each |
| busy | 6% of the time |
| queue depth while busy | 2.6 |
