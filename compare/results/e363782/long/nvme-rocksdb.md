RocksDB, all phases: [("flushed bytes", 2984954647), ("compaction read bytes", 48542614572), ("compaction written bytes", 48814324568), ("write stall microseconds", 0), ("block cache hits", 25491183), ("block cache misses", 5482242)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results-long/nvme/long-rocksdb.csv statistics=results-long/nvme/long-rocksdb.txt records=8000000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4000000 | 91.3 | 22.0 | 770.0 | 1212.4 | 2715.5 |
| begin | 4000000 | 0.2 | 0.2 | 0.7 | 1.1 | 106.5 |
| `get` that finds a value | 11506971 | 6.1 | 1.4 | 59.4 | 368.6 | 1117.0 |
| `get` that finds none | 1613036 | 27.3 | 18.9 | 344.1 | 450.6 | 1246.8 |
| scan of a prefix | 2560008 | 69.2 | 53.2 | 417.8 | 622.6 | 1730.7 |
| buffer the writes of a record | 8000000 | 2.7 | 1.5 | 12.0 | 21.0 | 114.3 |
| commit | 4000000 | 12.7 | 11.0 | 42.0 | 55.3 | 1427.2 |

Slowest transactions, in milliseconds, and the second they ended at: 2.7 at 82.3, 2.6 at 179.4, 2.6 at 311.6, 2.6 at 302.7, 2.5 at 152.8, 2.5 at 73.4, 2.4 at 302.4, 2.4 at 0.0, 2.4 at 179.4, 2.3 at 100.1.

| | fill | steady |
|---|---|---|
| seconds | 53.5 | 372.4 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 9731 MiB | 38817 MiB |
| written, as Linux sent to the disk | 9734 MiB | 38824 MiB |
| read from the disk | 1823 MiB | 42465 MiB |
| CPU seconds, all threads | 112.1 | 606.3 |
| slowest transaction, milliseconds | 7.1 | 2.7 |

| steady | |
|---|---|
| records a second, elapsed | 21480 |
| records a second, in the engine | 21898 |
| bytes in a record | 912 |
| seconds to settle afterwards | 9.7 |
| CPU seconds to settle | 7.4 |
| written for each byte received, settled | 5.70 |
| files at the end | 792 MiB |
| memory at most | 287 MiB |
| calls of merge operators | 8235452 |
| read | 19826997 found, 1613036 missing, digest 8cf16ab7b9052145 |
| contents | 8186514 pairs, digest 07a36107ce42a532 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 440.5 s |
| of that, counted by Linux as waiting for a disk | 60.6 s |
| CPU time, all threads | 728.6 s |
| `nvme2n1`: read, written | 45700, 49527 MiB |
| speed, both ways | 227 MB/s |
| requests | 3492 a second, 63 KiB each |
| busy | 36% of the time |
| queue depth while busy | 1.8 |
