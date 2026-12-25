RocksDB, all phases: [("flushed bytes", 36115216830), ("compaction read bytes", 249446963651), ("compaction written bytes", 245772517618), ("write stall microseconds", 1987981797), ("block cache hits", 217932396), ("block cache misses", 34735376)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-full-rocksdb-split1.csv split=1 batch=2 records=2000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 24000000 | 235.3 | 35.8 | 4849.7 | 12582.9 | 61499.7 |
| begin | 24000000 | 0.5 | 0.2 | 0.9 | 1.7 | 19990.1 |
| `get` that finds a value | 68941437 | 18.5 | 2.2 | 63.5 | 3801.1 | 61076.2 |
| `get` that finds none | 9778677 | 79.4 | 29.2 | 1409.0 | 9961.5 | 49360.4 |
| scan of a prefix | 15360184 | 150.7 | 48.1 | 3276.8 | 10485.8 | 52167.8 |
| buffer the writes of a record | 48000000 | 7.6 | 2.4 | 17.9 | 385.0 | 19238.8 |
| commit | 24000000 | 37.5 | 18.4 | 65.5 | 5111.8 | 32572.4 |

Slowest transactions, in milliseconds, and the second they ended at: 45.3 at 86.6, 40.9 at 137.2, 40.0 at 81.1, 38.7 at 18.7, 36.3 at 26.6, 35.5 at 155.7, 35.2 at 25.6, 34.7 at 29.5, 34.1 at 210.9, 33.4 at 122.3.

| | fill | steady |
|---|---|---|
| seconds | 281.2 | 248.6 |
| received, keys and values | 95359 MiB | 41752 MiB |
| written, as the program asked | 147499 MiB | 100594 MiB |
| written, as Linux sent to the disk | 147546 MiB | 100624 MiB |
| read from the disk | 3539 MiB | 24576 MiB |
| CPU seconds, all threads | 3352.4 | 3829.1 |
| slowest transaction, milliseconds | 1887.7 | 61.5 |

| steady | |
|---|---|
| records a second, elapsed | 193055 |
| records a second, in the engine | 204020 |
| bytes in a record | 912 |
| seconds to settle afterwards | 46.9 |
| CPU seconds to settle | 231.9 |
| written for each byte received, settled | 2.91 |
| files at the end | 596, 20309 MiB |
| memory at most | 3409 MiB |
| calls of merge operators | 94712731 |
| read | 118861825 found, 9778677 missing, digest f1689dfef207fc59 |
| contents | 196079605 pairs, digest 30c9c9a2e6c811a5 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 647.6 s |
| of that, counted by Linux as waiting for a disk | 12.9 s |
| CPU time, all threads | 7476.8 s |
| `nvme2n1`: read, written | 36623, 270553 MiB |
| speed, both ways | 497 MB/s |
| requests | 4604 a second, 106 KiB each |
| busy | 19% of the time |
| queue depth while busy | 5.0 |
