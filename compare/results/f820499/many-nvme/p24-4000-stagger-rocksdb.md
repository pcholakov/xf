RocksDB, all phases: [("flushed bytes", 29545144841), ("compaction read bytes", 307948160076), ("compaction written bytes", 321145201350), ("write stall microseconds", 0), ("block cache hits", 136378577), ("block cache misses", 24099931)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-4000-stagger-rocksdb.csv stagger=140000 batch=32 rate=4000 records=800000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 694601 | 7062.0 | 7209.0 | 14680.1 | 18874.4 | 29341.7 |
| begin | 694601 | 2.0 | 1.6 | 9.0 | 20.5 | 1238.6 |
| `get` that finds a value | 27561383 | 8.6 | 2.6 | 60.4 | 426.0 | 9987.6 |
| `get` that finds none | 3926750 | 33.7 | 23.6 | 344.1 | 1736.7 | 15780.9 |
| scan of a prefix | 6144256 | 64.5 | 43.0 | 401.4 | 2162.7 | 13430.9 |
| buffer the writes of a record | 19200000 | 5.9 | 3.4 | 24.1 | 34.8 | 9824.4 |
| commit | 694601 | 5795.1 | 5898.2 | 12058.6 | 15204.4 | 22177.3 |
| record, from arrival to commit | 19200000 | 1242002.8 | 251658.2 | 7918846.0 | 9395241.0 | 9530222.8 |

Slowest transactions, in milliseconds, and the second they ended at: 24.1 at 6.2, 23.5 at 106.5, 23.1 at 103.4, 22.8 at 154.2, 22.3 at 3.2, 22.0 at 103.2, 21.9 at 22.3, 21.6 at 166.3, 21.5 at 193.7, 21.1 at 176.7.

| | fill | steady |
|---|---|---|
| seconds | 702.6 | 206.4 |
| received, keys and values | 96758 MiB | 16701 MiB |
| written, as the program asked | 235209 MiB | 91417 MiB |
| written, as Linux sent to the disk | 235286 MiB | 91436 MiB |
| read from the disk | 0 MiB | 28225 MiB |
| CPU seconds, all threads | 4137.9 | 2128.3 |
| slowest transaction, milliseconds | 55.1 | 29.3 |

| steady | |
|---|---|
| records a second, elapsed | 93039 |
| records a second, in the engine | 93939 |
| bytes in a record | 912 |
| seconds to settle afterwards | 29.5 |
| CPU seconds to settle | 88.7 |
| written for each byte received, settled | 5.95 |
| files at the end | 359, 19277 MiB |
| memory at most | 2969 MiB |
| calls of merge operators | 75217693 |
| read | 47530187 found, 3926750 missing, digest 946e12a682958981 |
| contents | 195828181 pairs, digest 021735e4bc384d4f |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 1015.9 s |
| of that, counted by Linux as waiting for a disk | 22.7 s |
| CPU time, all threads | 6418.6 s |
| `nvme2n1`: read, written | 34844, 335928 MiB |
| speed, both ways | 383 MB/s |
| requests | 3514 a second, 106 KiB each |
| busy | 14% of the time |
| queue depth while busy | 5.9 |
