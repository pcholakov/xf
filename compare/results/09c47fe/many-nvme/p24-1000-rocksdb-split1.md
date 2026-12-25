RocksDB, all phases: [("flushed bytes", 25868072771), ("compaction read bytes", 156981079990), ("compaction written bytes", 159416927373), ("write stall microseconds", 2148181900), ("block cache hits", 99939821), ("block cache misses", 10869540)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=final/nvme/p24-1000-rocksdb-split1.csv split=1 stagger=140000 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4800000 | 42.0 | 15.1 | 100.4 | 344.1 | 450.6 | 1032.2 | 1723.5 |
| begin | 4800000 | 0.5 | 0.4 | 0.7 | 2.5 | 5.4 | 8.7 | 967.1 |
| `get` that finds a value | 6887694 | 6.6 | 2.9 | 27.6 | 45.1 | 67.6 | 176.1 | 1125.5 |
| `get` that finds none | 984441 | 21.4 | 25.1 | 41.0 | 61.4 | 96.3 | 401.4 | 1267.6 |
| scan of a prefix | 1536140 | 42.6 | 36.9 | 90.1 | 118.8 | 155.6 | 344.1 | 1279.8 |
| buffer the writes of a record | 4800000 | 3.0 | 1.8 | 6.0 | 10.2 | 17.9 | 24.6 | 666.3 |
| commit | 4800000 | 10.9 | 6.9 | 23.6 | 34.8 | 47.1 | 999.4 | 1573.5 |
| record, from arrival to commit | 4800000 | 98.2 | 73.7 | 159.7 | 401.4 | 516.1 | 1081.3 | 1785.7 |
| transaction of 128, while filling | 875213 | 6221.5 | 2228.2 | 8650.8 | 21495.8 | 1207959.6 | 1610612.7 | 1872702.5 |

Slowest transactions, in milliseconds, and the second they ended at: 1.3 at 88.2, 1.2 at 52.9, 1.2 at 35.3, 1.2 at 105.8, 1.1 at 123.5, 1.1 at 70.6, 1.1 at 97.0, 1.1 at 185.2, 1.1 at 79.4, 1.1 at 194.0.

| | fill | steady |
|---|---|---|
| seconds | 288.4 | 200.0 |
| received, keys and values | 96758 MiB | 4175 MiB |
| written, as the program asked | 154579 MiB | 20874 MiB |
| written, as Linux sent to the disk | 154627 MiB | 20880 MiB |
| read from the disk | 3357 MiB | 0 MiB |
| CPU seconds, all threads | 3411.7 | 390.9 |
| slowest transaction, milliseconds | 1872.7 | 1.7 |

| steady | |
|---|---|
| records a second, elapsed | 23999 |
| records a second, in the engine | 571836 |
| bytes in a record | 912 |
| seconds to settle afterwards | 8.9 |
| CPU seconds to settle | 8.8 |
| written for each byte received, settled | 5.31 |
| files at the end | 543, 19449 MiB |
| memory at most | 3302 MiB |
| calls of merge operators | 64917978 |
| read | 11880114 found, 984441 missing, digest 7df71ea1fb9a5087 |
| contents | 195642030 pairs, digest 13a44c39b4d394c2 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 556.8 s |
| of that, counted by Linux as waiting for a disk | 1.3 s |
| CPU time, all threads | 3870.8 s |
| `nvme2n1`: read, written | 3357, 177939 MiB |
| speed, both ways | 341 MB/s |
| requests | 2754 a second, 121 KiB each |
| busy | 7% of the time |
| queue depth while busy | 9.4 |
