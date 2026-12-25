RocksDB, all phases: [("flushed bytes", 21444145280), ("compaction read bytes", 478448984748), ("compaction written bytes", 478919609306), ("write stall microseconds", 0), ("block cache hits", 76205160), ("block cache misses", 20163220)]
rocksdb /mnt/nvme/xf-v4/store retained=2000000 timeline=results/nvme/large-hard-rocksdb.csv batch=2 random=100 records=10000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 5000000 | 338.0 | 29.2 | 2555.9 | 3801.1 | 7168.4 |
| begin | 5000000 | 0.3 | 0.2 | 1.2 | 1.6 | 618.8 |
| `get` that finds a value | 14399988 | 36.8 | 1.9 | 450.6 | 639.0 | 1761.7 |
| `get` that finds none | 1999996 | 157.1 | 184.3 | 557.1 | 802.8 | 1943.8 |
| scan of a prefix | 3199964 | 223.2 | 229.4 | 671.7 | 966.7 | 3737.7 |
| buffer the writes of a record | 10000000 | 3.5 | 1.8 | 15.1 | 26.6 | 156.2 |
| commit | 5000000 | 18.9 | 14.6 | 61.4 | 81.9 | 1834.5 |

Slowest transactions, in milliseconds, and the second they ended at: 7.2 at 1610.7, 7.0 at 1256.8, 6.9 at 1320.3, 6.8 at 1622.9, 6.5 at 1436.8, 6.4 at 1054.3, 6.4 at 1658.9, 6.3 at 285.0, 6.3 at 238.2, 6.2 at 291.1.

| | fill | steady |
|---|---|---|
| seconds | 1655.0 | 1703.5 |
| received, keys and values | 39727 MiB | 8698 MiB |
| written, as the program asked | 304624 MiB | 171366 MiB |
| written, as Linux sent to the disk | 304679 MiB | 171388 MiB |
| read from the disk | 450049 MiB | 441337 MiB |
| CPU seconds, all threads | 2738.7 | 1719.2 |
| slowest transaction, milliseconds | 24.4 | 7.2 |

| steady | |
|---|---|
| records a second, elapsed | 5870 |
| records a second, in the engine | 5917 |
| bytes in a record | 912 |
| seconds to settle afterwards | 14.5 |
| CPU seconds to settle | 10.3 |
| written for each byte received, settled | 19.85 |
| files at the end | 261, 14860 MiB |
| memory at most | 329 MiB |
| calls of merge operators | 33100483 |
| read | 24799878 found, 1999996 missing, digest 6d303b457699037b |
| contents | 78401809 pairs, digest 0d9e44df3b26ed98 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 3454.1 s |
| of that, counted by Linux as waiting for a disk | 763.2 s |
| CPU time, all threads | 4505.9 s |
| `nvme2n1`: read, written | 907432, 478247 MiB |
| speed, both ways | 421 MB/s |
| requests | 5403 a second, 76 KiB each |
| busy | 72% of the time |
| queue depth while busy | 1.7 |
