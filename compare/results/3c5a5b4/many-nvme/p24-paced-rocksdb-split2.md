RocksDB, all phases: [("flushed bytes", 25404086804), ("compaction read bytes", 79517323290), ("compaction written bytes", 78069034287), ("write stall microseconds", 1952977708), ("block cache hits", 86295706), ("block cache misses", 10052795)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-paced-rocksdb-split2.csv split=2 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4799998 | 43.1 | 15.4 | 344.1 | 466.9 | 2056.6 |
| begin | 4799998 | 0.6 | 0.4 | 2.6 | 6.0 | 827.7 |
| `get` that finds a value | 6887118 | 7.0 | 2.9 | 50.2 | 77.8 | 1763.2 |
| `get` that finds none | 984845 | 22.4 | 26.1 | 67.6 | 151.6 | 1548.5 |
| scan of a prefix | 1536172 | 42.7 | 37.9 | 118.8 | 163.8 | 1772.9 |
| buffer the writes of a record | 4800000 | 3.1 | 1.8 | 10.2 | 17.9 | 696.0 |
| commit | 4799998 | 11.2 | 7.0 | 36.9 | 48.1 | 1513.7 |
| record, from arrival to commit | 4800000 | 100.7 | 73.7 | 409.6 | 540.7 | 4200.0 |

Slowest transactions, in milliseconds, and the second they ended at: 1.5 at 88.2, 1.5 at 15.2, 1.3 at 167.6, 1.3 at 105.8, 1.3 at 17.6, 1.3 at 158.8, 1.2 at 26.5, 1.2 at 185.2, 1.2 at 176.4, 1.2 at 35.3.

| | fill | steady |
|---|---|---|
| seconds | 410.4 | 200.0 |
| received, keys and values | 95359 MiB | 4175 MiB |
| written, as the program asked | 76781 MiB | 9195 MiB |
| written, as Linux sent to the disk | 76811 MiB | 9199 MiB |
| read from the disk | 1903 MiB | 0 MiB |
| CPU seconds, all threads | 2773.1 | 306.0 |
| slowest transaction, milliseconds | 679.4 | 2.1 |

| steady | |
|---|---|
| records a second, elapsed | 23999 |
| records a second, in the engine | 557220 |
| bytes in a record | 912 |
| seconds to settle afterwards | 94.3 |
| CPU seconds to settle | 94.0 |
| written for each byte received, settled | 5.25 |
| files at the end | 520, 19035 MiB |
| memory at most | 3206 MiB |
| calls of merge operators | 63767690 |
| read | 11879474 found, 984845 missing, digest 477e25263ae31a9b |
| contents | 195618107 pairs, digest 32e68a31aa07dbb6 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 764.5 s |
| of that, counted by Linux as waiting for a disk | 6.1 s |
| CPU time, all threads | 3232.9 s |
| `nvme2n1`: read, written | 1903, 99287 MiB |
| speed, both ways | 139 MB/s |
| requests | 1135 a second, 119 KiB each |
| busy | 3% of the time |
| queue depth while busy | 7.5 |
