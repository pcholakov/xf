RocksDB, all phases: [("flushed bytes", 2984893826), ("compaction read bytes", 49083234079), ("compaction written bytes", 49403706756), ("write stall microseconds", 0), ("block cache hits", 26341436), ("block cache misses", 5496339)]
rocksdb /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/long-rocksdb.csv statistics=results/nvme/long-rocksdb.txt records=8000000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4000000 | 94.5 | 22.5 | 802.8 | 1245.2 | 3476.8 |
| begin | 4000000 | 0.2 | 0.2 | 0.8 | 1.1 | 648.9 |
| `get` that finds a value | 11506971 | 6.4 | 1.4 | 65.5 | 376.8 | 1123.8 |
| `get` that finds none | 1613036 | 28.7 | 19.5 | 360.4 | 466.9 | 1138.4 |
| scan of a prefix | 2560008 | 71.4 | 54.3 | 426.0 | 655.4 | 1607.3 |
| buffer the writes of a record | 8000000 | 2.7 | 1.5 | 12.3 | 21.5 | 163.8 |
| commit | 4000000 | 13.1 | 11.3 | 43.0 | 58.4 | 1335.7 |

Slowest transactions, in milliseconds, and the second they ended at: 3.5 at 15.1, 3.0 at 15.1, 3.0 at 14.6, 2.7 at 15.0, 2.6 at 210.8, 2.6 at 14.8, 2.5 at 14.9, 2.4 at 14.7, 2.4 at 15.1, 2.4 at 14.5.

| | fill | steady |
|---|---|---|
| seconds | 57.2 | 385.1 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 10332 MiB | 39329 MiB |
| written, as Linux sent to the disk | 10336 MiB | 39336 MiB |
| read from the disk | 2148 MiB | 43298 MiB |
| CPU seconds, all threads | 116.0 | 624.8 |
| slowest transaction, milliseconds | 5.9 | 3.5 |

| steady | |
|---|---|
| records a second, elapsed | 20773 |
| records a second, in the engine | 21169 |
| bytes in a record | 912 |
| seconds to settle afterwards | 4.0 |
| CPU seconds to settle | 3.4 |
| written for each byte received, settled | 5.70 |
| files at the end | 23, 819 MiB |
| memory at most | 295 MiB |
| calls of merge operators | 8235324 |
| read | 19826997 found, 1613036 missing, digest 8cf16ab7b9052145 |
| contents | 8186514 pairs, digest 07a36107ce42a532 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 452.5 s |
| of that, counted by Linux as waiting for a disk | 57.0 s |
| CPU time, all threads | 747.4 s |
| `nvme2n1`: read, written | 46432, 50096 MiB |
| speed, both ways | 224 MB/s |
| requests | 3446 a second, 63 KiB each |
| busy | 36% of the time |
| queue depth while busy | 1.8 |
