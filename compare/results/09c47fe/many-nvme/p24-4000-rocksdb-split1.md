RocksDB, all phases: [("flushed bytes", 29418364996), ("compaction read bytes", 231774337734), ("compaction written bytes", 234319179759), ("write stall microseconds", 2111434811), ("block cache hits", 133586097), ("block cache misses", 20010040)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=final/nvme/p24-4000-rocksdb-split1.csv split=1 stagger=140000 batch=32 rate=4000 records=800000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 15059988 | 82.3 | 20.5 | 200.7 | 966.7 | 3014.7 | 6160.4 | 20586.5 |
| begin | 15059988 | 0.6 | 0.5 | 0.9 | 1.8 | 9.5 | 79.9 | 4121.0 |
| `get` that finds a value | 27561383 | 9.9 | 3.1 | 31.7 | 65.5 | 606.2 | 2490.4 | 15658.9 |
| `get` that finds none | 3926750 | 36.0 | 27.6 | 53.2 | 303.1 | 1835.0 | 4718.6 | 15239.9 |
| scan of a prefix | 6144256 | 74.1 | 47.1 | 124.9 | 622.6 | 2228.2 | 4587.5 | 17604.0 |
| buffer the writes of a record | 19200000 | 4.7 | 2.5 | 9.0 | 18.9 | 120.8 | 852.0 | 8041.2 |
| commit | 15059988 | 18.0 | 9.2 | 33.8 | 108.5 | 573.4 | 1769.5 | 12954.4 |
| record, from arrival to commit | 19200000 | 447.5 | 102.4 | 1179.6 | 4587.5 | 9961.5 | 16515.1 | 34755.3 |
| transaction of 128, while filling | 875213 | 6196.7 | 2228.2 | 8650.8 | 22544.4 | 1174405.1 | 1610612.7 | 1901980.4 |

Slowest transactions, in milliseconds, and the second they ended at: 18.1 at 63.4, 15.9 at 103.2, 14.1 at 153.1, 13.0 at 184.1, 12.6 at 185.9, 12.6 at 151.7, 11.8 at 47.8, 11.7 at 128.1, 10.0 at 150.4, 9.9 at 90.0.

| | fill | steady |
|---|---|---|
| seconds | 290.0 | 200.0 |
| received, keys and values | 96758 MiB | 16701 MiB |
| written, as the program asked | 154782 MiB | 93464 MiB |
| written, as Linux sent to the disk | 154831 MiB | 93484 MiB |
| read from the disk | 3618 MiB | 24517 MiB |
| CPU seconds, all threads | 3391.1 | 2286.6 |
| slowest transaction, milliseconds | 1902.0 | 20.6 |

| steady | |
|---|---|
| records a second, elapsed | 95997 |
| records a second, in the engine | 371729 |
| bytes in a record | 912 |
| seconds to settle afterwards | 22.0 |
| CPU seconds to settle | 27.8 |
| written for each byte received, settled | 5.80 |
| files at the end | 528, 19255 MiB |
| memory at most | 3348 MiB |
| calls of merge operators | 75218747 |
| read | 47530187 found, 3926750 missing, digest 946e12a682958981 |
| contents | 195828181 pairs, digest 021735e4bc384d4f |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 575.1 s |
| of that, counted by Linux as waiting for a disk | 10.5 s |
| CPU time, all threads | 5764.6 s |
| `nvme2n1`: read, written | 30356, 252934 MiB |
| speed, both ways | 517 MB/s |
| requests | 4752 a second, 106 KiB each |
| busy | 18% of the time |
| queue depth while busy | 5.6 |
