RocksDB, all phases: [("flushed bytes", 33108225502), ("compaction read bytes", 223598422131), ("compaction written bytes", 221232314986), ("write stall microseconds", 2051520870), ("block cache hits", 218110799), ("block cache misses", 31874594)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-full-noindex-rocksdb-split1.csv indexes=0 split=1 batch=2 records=2000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 24000000 | 217.0 | 30.2 | 4456.4 | 11796.5 | 58247.2 |
| begin | 24000000 | 0.5 | 0.2 | 0.8 | 1.5 | 15016.4 |
| `get` that finds a value | 68941437 | 17.8 | 2.3 | 64.5 | 3538.9 | 49703.2 |
| `get` that finds none | 9778677 | 75.3 | 28.7 | 1278.0 | 9175.0 | 50906.5 |
| scan of a prefix | 15360184 | 147.4 | 47.1 | 3211.3 | 10223.6 | 54144.4 |
| buffer the writes of a record | 48000000 | 5.7 | 2.4 | 13.8 | 30.7 | 19035.0 |
| commit | 24000000 | 28.9 | 14.1 | 48.1 | 3866.6 | 20873.2 |

Slowest transactions, in milliseconds, and the second they ended at: 40.7 at 44.0, 37.5 at 137.2, 36.0 at 168.5, 34.0 at 64.2, 33.9 at 107.7, 32.8 at 70.8, 32.3 at 134.1, 31.5 at 44.1, 31.2 at 145.4, 31.1 at 52.4.

| | fill | steady |
|---|---|---|
| seconds | 246.4 | 229.5 |
| received, keys and values | 84370 MiB | 36123 MiB |
| written, as the program asked | 132330 MiB | 92312 MiB |
| written, as Linux sent to the disk | 132369 MiB | 92339 MiB |
| read from the disk | 3966 MiB | 21849 MiB |
| CPU seconds, all threads | 2694.8 | 3541.9 |
| slowest transaction, milliseconds | 1832.9 | 58.2 |

| steady | |
|---|---|
| records a second, elapsed | 209144 |
| records a second, in the engine | 221157 |
| bytes in a record | 789 |
| seconds to settle afterwards | 38.4 |
| CPU seconds to settle | 198.9 |
| written for each byte received, settled | 3.05 |
| files at the end | 555, 18793 MiB |
| memory at most | 3354 MiB |
| calls of merge operators | 0 |
| read | 118861825 found, 9778677 missing, digest 502721cb065cacc3 |
| contents | 165195842 pairs, digest b2d5fd3e39a04ed7 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 574.2 s |
| of that, counted by Linux as waiting for a disk | 10.4 s |
| CPU time, all threads | 6490.2 s |
| `nvme2n1`: read, written | 31134, 244046 MiB |
| speed, both ways | 503 MB/s |
| requests | 4726 a second, 104 KiB each |
| busy | 19% of the time |
| queue depth while busy | 5.0 |
