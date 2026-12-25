RocksDB, all phases: [("flushed bytes", 29419839250), ("compaction read bytes", 233566653702), ("compaction written bytes", 236039351238), ("write stall microseconds", 1980390518), ("block cache hits", 134084607), ("block cache misses", 19875824)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-4000-stagger-rocksdb-split1.csv split=1 stagger=140000 batch=32 rate=4000 records=800000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 14300331 | 91.1 | 21.5 | 1081.3 | 3473.4 | 25001.3 |
| begin | 14300331 | 0.7 | 0.5 | 1.7 | 14.1 | 8964.5 |
| `get` that finds a value | 27561383 | 10.4 | 3.2 | 67.6 | 655.4 | 20924.6 |
| `get` that finds none | 3926750 | 37.5 | 28.7 | 319.5 | 2064.4 | 24884.2 |
| scan of a prefix | 6144256 | 78.5 | 48.1 | 671.7 | 2555.9 | 18971.0 |
| buffer the writes of a record | 19200000 | 5.1 | 2.7 | 20.0 | 159.7 | 14033.8 |
| commit | 14300331 | 19.6 | 9.7 | 129.0 | 639.0 | 13288.6 |
| record, from arrival to commit | 19200000 | 539.9 | 120.8 | 5374.0 | 11534.3 | 31835.4 |

Slowest transactions, in milliseconds, and the second they ended at: 13.6 at 157.4, 12.4 at 35.4, 11.5 at 98.8, 11.3 at 35.7, 11.1 at 62.8, 11.1 at 151.7, 10.2 at 191.5, 9.4 at 74.9, 9.4 at 61.4, 9.4 at 198.7.

| | fill | steady |
|---|---|---|
| seconds | 292.1 | 200.0 |
| received, keys and values | 96758 MiB | 16701 MiB |
| written, as the program asked | 153260 MiB | 93578 MiB |
| written, as Linux sent to the disk | 153309 MiB | 93598 MiB |
| read from the disk | 3530 MiB | 23773 MiB |
| CPU seconds, all threads | 3497.1 | 2373.3 |
| slowest transaction, milliseconds | 1729.6 | 25.0 |

| steady | |
|---|---|
| records a second, elapsed | 95995 |
| records a second, in the engine | 353530 |
| bytes in a record | 912 |
| seconds to settle afterwards | 30.2 |
| CPU seconds to settle | 61.7 |
| written for each byte received, settled | 5.99 |
| files at the end | 525, 19164 MiB |
| memory at most | 3372 MiB |
| calls of merge operators | 75218886 |
| read | 47530187 found, 3926750 missing, digest 946e12a682958981 |
| contents | 195828181 pairs, digest 021735e4bc384d4f |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 593.5 s |
| of that, counted by Linux as waiting for a disk | 14.2 s |
| CPU time, all threads | 5994.5 s |
| `nvme2n1`: read, written | 31348, 254588 MiB |
| speed, both ways | 505 MB/s |
| requests | 4626 a second, 107 KiB each |
| busy | 19% of the time |
| queue depth while busy | 5.2 |
