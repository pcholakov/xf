RocksDB, all phases: [("flushed bytes", 2490876377), ("compaction read bytes", 42509071980), ("compaction written bytes", 43013449458), ("write stall microseconds", 0), ("block cache hits", 17739515), ("block cache misses", 4320349)]
rocksdb /mnt/ebs/xf-compare/v3/store memory=0 retained=200000 timeline=results/ebs/long32-rocksdb.csv batch=32 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 3296.1 | 2818.0 | 11534.3 | 17301.5 | 41316.2 |
| begin | 187500 | 0.9 | 0.8 | 1.5 | 10.5 | 362.7 |
| `get` that finds a value | 8627690 | 14.6 | 1.6 | 720.9 | 1081.3 | 7321.0 |
| `get` that finds none | 1212318 | 82.0 | 20.0 | 1032.2 | 1409.0 | 6433.0 |
| scan of a prefix | 1920032 | 173.2 | 49.2 | 1179.6 | 1966.1 | 7346.7 |
| buffer the writes of a record | 6000000 | 3.9 | 2.0 | 17.4 | 27.6 | 387.3 |
| commit | 187500 | 197.7 | 196.6 | 303.1 | 1179.6 | 1514.5 |

Slowest transactions, in milliseconds, and the second they ended at: 41.3 at 0.0, 36.1 at 18.2, 33.3 at 18.7, 30.2 at 20.5, 29.3 at 19.7, 28.4 at 0.3, 28.3 at 21.9, 28.2 at 18.9, 27.9 at 18.1, 27.5 at 0.2.

| | fill | steady |
|---|---|---|
| seconds | 69.3 | 622.5 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 10253 MiB | 32326 MiB |
| written, as Linux sent to the disk | 10257 MiB | 32332 MiB |
| read from the disk | 2153 MiB | 30686 MiB |
| CPU seconds, all threads | 115.3 | 507.4 |
| slowest transaction, milliseconds | 17.1 | 41.3 |

| steady | |
|---|---|
| records a second, elapsed | 9638 |
| records a second, in the engine | 9708 |
| bytes in a record | 912 |
| seconds to settle afterwards | 12.5 |
| CPU seconds to settle | 6.9 |
| written for each byte received, settled | 6.35 |
| files at the end | 20, 790 MiB |
| memory at most | 260 MiB |
| calls of merge operators | 6804866 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 710.6 s |
| of that, counted by Linux as waiting for a disk | 284.7 s |
| CPU time, all threads | 632.3 s |
| `nvme1n1`: read, written | 33858, 43511 MiB |
| speed, both ways | 114 MB/s |
| requests | 1235 a second, 90 KiB each |
| busy | 70% of the time |
| queue depth while busy | 2.3 |
