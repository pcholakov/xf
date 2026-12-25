RocksDB, all phases: [("flushed bytes", 29545507710), ("compaction read bytes", 310228645291), ("compaction written bytes", 323451029633), ("write stall microseconds", 0), ("block cache hits", 133972313), ("block cache misses", 24125196)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=final/nvme/p24-4000-rocksdb.csv stagger=140000 batch=32 rate=4000 records=800000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 748453 | 6393.8 | 6553.6 | 9699.3 | 13893.6 | 17825.8 | 21495.8 | 25875.6 |
| begin | 748453 | 1.9 | 1.6 | 2.4 | 8.7 | 20.0 | 241.7 | 1389.1 |
| `get` that finds a value | 27561383 | 7.8 | 2.6 | 27.6 | 57.3 | 311.3 | 1638.4 | 11252.9 |
| `get` that finds none | 3926750 | 28.8 | 23.0 | 52.2 | 180.2 | 1179.6 | 3080.2 | 9297.2 |
| scan of a prefix | 6144256 | 59.2 | 41.0 | 114.7 | 319.5 | 1703.9 | 3801.1 | 12960.3 |
| buffer the writes of a record | 19200000 | 5.6 | 3.3 | 12.3 | 23.0 | 33.8 | 385.0 | 8582.9 |
| commit | 748453 | 5323.7 | 5505.0 | 7995.4 | 11534.3 | 14417.9 | 17301.5 | 22769.0 |
| record, from arrival to commit | 19200000 | 980369.7 | 394264.6 | 3087007.7 | 4831838.2 | 5368709.1 | 5502926.8 | 5518530.5 |
| transaction of 128, while filling | 875213 | 18895.5 | 18874.4 | 23068.7 | 29884.4 | 36700.2 | 41943.0 | 53373.0 |

Slowest transactions, in milliseconds, and the second they ended at: 22.5 at 174.1, 21.8 at 154.7, 21.5 at 21.0, 21.4 at 178.0, 20.9 at 149.1, 20.7 at 124.6, 20.6 at 8.9, 20.0 at 178.6, 19.6 at 90.7, 19.0 at 20.9.

| | fill | steady |
|---|---|---|
| seconds | 701.3 | 200.8 |
| received, keys and values | 96758 MiB | 16701 MiB |
| written, as the program asked | 232124 MiB | 92904 MiB |
| written, as Linux sent to the disk | 232201 MiB | 92923 MiB |
| read from the disk | 198 MiB | 22565 MiB |
| CPU seconds, all threads | 4019.7 | 2049.8 |
| slowest transaction, milliseconds | 53.4 | 25.9 |

| steady | |
|---|---|
| records a second, elapsed | 95613 |
| records a second, in the engine | 96292 |
| bytes in a record | 912 |
| seconds to settle afterwards | 25.6 |
| CPU seconds to settle | 123.8 |
| written for each byte received, settled | 6.26 |
| files at the end | 354, 19137 MiB |
| memory at most | 2995 MiB |
| calls of merge operators | 75217188 |
| read | 47530187 found, 3926750 missing, digest 946e12a682958981 |
| contents | 195828181 pairs, digest 021735e4bc384d4f |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 1004.4 s |
| of that, counted by Linux as waiting for a disk | 18.4 s |
| CPU time, all threads | 6255.8 s |
| `nvme2n1`: read, written | 30004, 338100 MiB |
| speed, both ways | 384 MB/s |
| requests | 3421 a second, 110 KiB each |
| busy | 13% of the time |
| queue depth while busy | 6.2 |
