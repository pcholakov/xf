RocksDB, all phases: [("flushed bytes", 2490967908), ("compaction read bytes", 39428948688), ("compaction written bytes", 39791876443), ("write stall microseconds", 0), ("block cache hits", 19929050), ("block cache misses", 4257736)]
rocksdb /mnt/nvme/xf-compare/v3/store memory=0 retained=200000 timeline=results/nvme/long32-rocksdb.csv batch=32 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 1527.3 | 1409.0 | 4128.8 | 5636.1 | 8515.9 |
| begin | 187500 | 0.8 | 0.7 | 1.4 | 6.4 | 493.8 |
| `get` that finds a value | 8627690 | 6.5 | 1.5 | 65.5 | 376.8 | 1237.4 |
| `get` that finds none | 1212318 | 28.8 | 19.5 | 360.4 | 466.9 | 1075.5 |
| scan of a prefix | 1920032 | 71.4 | 56.3 | 426.0 | 655.4 | 1283.2 |
| buffer the writes of a record | 6000000 | 3.7 | 2.0 | 15.6 | 25.1 | 318.6 |
| commit | 187500 | 193.6 | 192.5 | 303.1 | 655.4 | 1440.7 |

Slowest transactions, in milliseconds, and the second they ended at: 8.5 at 12.3, 8.5 at 12.2, 8.2 at 287.8, 8.1 at 0.0, 7.9 at 171.5, 7.8 at 74.2, 7.7 at 21.4, 7.6 at 12.1, 7.5 at 172.0, 7.4 at 287.6.

| | fill | steady |
|---|---|---|
| seconds | 57.2 | 290.6 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 10034 MiB | 29775 MiB |
| written, as Linux sent to the disk | 10037 MiB | 29781 MiB |
| read from the disk | 2080 MiB | 32567 MiB |
| CPU seconds, all threads | 115.3 | 471.3 |
| slowest transaction, milliseconds | 8.9 | 8.5 |

| steady | |
|---|---|
| records a second, elapsed | 20649 |
| records a second, in the engine | 20952 |
| bytes in a record | 912 |
| seconds to settle afterwards | 5.9 |
| CPU seconds to settle | 4.8 |
| written for each byte received, settled | 5.81 |
| files at the end | 21, 805 MiB |
| memory at most | 285 MiB |
| calls of merge operators | 6805098 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 358.1 s |
| of that, counted by Linux as waiting for a disk | 44.2 s |
| CPU time, all threads | 594.5 s |
| `nvme2n1`: read, written | 35475, 40434 MiB |
| speed, both ways | 222 MB/s |
| requests | 3363 a second, 65 KiB each |
| busy | 35% of the time |
| queue depth while busy | 1.8 |
