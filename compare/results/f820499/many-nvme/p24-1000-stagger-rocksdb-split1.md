RocksDB, all phases: [("flushed bytes", 25874223249), ("compaction read bytes", 156495385512), ("compaction written bytes", 158943226165), ("write stall microseconds", 1977249953), ("block cache hits", 99816909), ("block cache misses", 10693159)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-1000-stagger-rocksdb-split1.csv split=1 stagger=140000 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4800000 | 43.9 | 15.9 | 352.3 | 466.9 | 1913.6 |
| begin | 4800000 | 0.6 | 0.5 | 2.6 | 5.9 | 1063.6 |
| `get` that finds a value | 6887694 | 7.0 | 2.9 | 52.2 | 73.7 | 1179.0 |
| `get` that finds none | 984441 | 22.7 | 25.6 | 67.6 | 100.4 | 1279.5 |
| scan of a prefix | 1536140 | 43.2 | 37.9 | 118.8 | 155.6 | 1212.5 |
| buffer the writes of a record | 4800000 | 3.2 | 1.8 | 13.6 | 19.5 | 679.9 |
| commit | 4800000 | 11.5 | 7.2 | 37.9 | 49.2 | 1499.7 |
| record, from arrival to commit | 4800000 | 102.2 | 73.7 | 417.8 | 540.7 | 1980.1 |

Slowest transactions, in milliseconds, and the second they ended at: 1.4 at 167.6, 1.4 at 176.4, 1.3 at 105.8, 1.3 at 114.6, 1.3 at 88.2, 1.3 at 70.5, 1.3 at 52.9, 1.3 at 158.8, 1.2 at 141.1, 1.2 at 35.3.

| | fill | steady |
|---|---|---|
| seconds | 286.3 | 200.0 |
| received, keys and values | 96758 MiB | 4175 MiB |
| written, as the program asked | 152481 MiB | 22779 MiB |
| written, as Linux sent to the disk | 152529 MiB | 22785 MiB |
| read from the disk | 3224 MiB | 0 MiB |
| CPU seconds, all threads | 3451.7 | 425.9 |
| slowest transaction, milliseconds | 1811.3 | 1.9 |

| steady | |
|---|---|
| records a second, elapsed | 23999 |
| records a second, in the engine | 546976 |
| bytes in a record | 912 |
| seconds to settle afterwards | 7.6 |
| CPU seconds to settle | 8.0 |
| written for each byte received, settled | 5.70 |
| files at the end | 531, 19365 MiB |
| memory at most | 3306 MiB |
| calls of merge operators | 64917970 |
| read | 11880114 found, 984441 missing, digest 7df71ea1fb9a5087 |
| contents | 195642030 pairs, digest 13a44c39b4d394c2 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 555.1 s |
| of that, counted by Linux as waiting for a disk | 1.2 s |
| CPU time, all threads | 3946.9 s |
| `nvme2n1`: read, written | 3224, 177440 MiB |
| speed, both ways | 341 MB/s |
| requests | 2752 a second, 121 KiB each |
| busy | 7% of the time |
| queue depth while busy | 9.8 |
