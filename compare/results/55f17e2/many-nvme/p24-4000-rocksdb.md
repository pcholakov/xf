RocksDB, all phases: [("flushed bytes", 29148598692), ("compaction read bytes", 307394994668), ("compaction written bytes", 320637339560), ("write stall microseconds", 0), ("block cache hits", 131977170), ("block cache misses", 23448547)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-4000-rocksdb.csv batch=32 rate=4000 records=800000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 731292 | 6576.0 | 6946.8 | 14680.1 | 19398.7 | 31142.5 |
| begin | 731292 | 2.1 | 1.6 | 9.2 | 21.0 | 2440.6 |
| `get` that finds a value | 27558926 | 8.2 | 2.6 | 60.4 | 385.0 | 14395.7 |
| `get` that finds none | 3928977 | 31.8 | 23.6 | 286.7 | 1540.1 | 12626.7 |
| scan of a prefix | 6144128 | 62.4 | 42.0 | 385.0 | 1966.1 | 10929.8 |
| buffer the writes of a record | 19200000 | 5.6 | 3.3 | 23.0 | 33.8 | 10246.4 |
| commit | 731292 | 5421.0 | 5767.2 | 12058.6 | 15728.6 | 24995.3 |
| record, from arrival to commit | 19200000 | 1796067.5 | 1140850.7 | 8321499.1 | 9311008.5 | 9311008.5 |

Slowest transactions, in milliseconds, and the second they ended at: 24.9 at 140.6, 23.2 at 18.1, 23.0 at 147.2, 22.4 at 151.8, 22.2 at 32.3, 22.0 at 44.3, 21.9 at 151.2, 21.4 at 93.9, 21.3 at 4.5, 21.3 at 151.7.

| | fill | steady |
|---|---|---|
| seconds | 680.5 | 202.5 |
| received, keys and values | 95359 MiB | 16701 MiB |
| written, as the program asked | 231589 MiB | 88661 MiB |
| written, as Linux sent to the disk | 231665 MiB | 88680 MiB |
| read from the disk | 1121 MiB | 26903 MiB |
| CPU seconds, all threads | 4046.9 | 2029.5 |
| slowest transaction, milliseconds | 45.7 | 31.1 |

| steady | |
|---|---|
| records a second, elapsed | 94828 |
| records a second, in the engine | 95822 |
| bytes in a record | 912 |
| seconds to settle afterwards | 51.5 |
| CPU seconds to settle | 135.2 |
| written for each byte received, settled | 6.11 |
| files at the end | 350, 19043 MiB |
| memory at most | 3257 MiB |
| calls of merge operators | 74066757 |
| read | 47527146 found, 3928977 missing, digest 4951646f5e24cffe |
| contents | 195811135 pairs, digest b303b7e85c39e92e |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 1011.8 s |
| of that, counted by Linux as waiting for a disk | 24.5 s |
| CPU time, all threads | 6274.0 s |
| `nvme2n1`: read, written | 35645, 335030 MiB |
| speed, both ways | 384 MB/s |
| requests | 3521 a second, 107 KiB each |
| busy | 15% of the time |
| queue depth while busy | 5.8 |
