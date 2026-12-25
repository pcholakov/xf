RocksDB, all phases: [("flushed bytes", 36291241034), ("compaction read bytes", 436742073610), ("compaction written bytes", 449717126337), ("write stall microseconds", 0), ("block cache hits", 197410617), ("block cache misses", 40808493)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-full-rocksdb.csv batch=2 records=2000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 24000000 | 844.9 | 802.8 | 2228.2 | 3866.6 | 18396.0 |
| begin | 24000000 | 1.4 | 1.2 | 3.0 | 18.4 | 4724.3 |
| `get` that finds a value | 68941437 | 10.7 | 3.7 | 71.7 | 442.4 | 11914.4 |
| `get` that finds none | 9778677 | 40.2 | 29.7 | 393.2 | 720.9 | 9307.0 |
| scan of a prefix | 15360184 | 64.3 | 53.2 | 450.6 | 802.8 | 16150.3 |
| buffer the writes of a record | 48000000 | 5.3 | 3.8 | 18.9 | 30.2 | 4677.6 |
| commit | 24000000 | 744.6 | 720.9 | 1998.8 | 3735.6 | 9545.3 |

Slowest transactions, in milliseconds, and the second they ended at: 8.7 at 29.2, 7.8 at 222.4, 7.8 at 192.2, 7.6 at 723.0, 7.4 at 426.4, 7.3 at 823.4, 7.2 at 117.6, 7.2 at 118.3, 7.1 at 656.0, 7.1 at 823.4.

| | fill | steady |
|---|---|---|
| seconds | 674.2 | 851.7 |
| received, keys and values | 95359 MiB | 41752 MiB |
| written, as the program asked | 234211 MiB | 226214 MiB |
| written, as Linux sent to the disk | 234287 MiB | 226260 MiB |
| read from the disk | 1093 MiB | 81054 MiB |
| CPU seconds, all threads | 4077.0 | 5996.7 |
| slowest transaction, milliseconds | 54.8 | 18.4 |

| steady | |
|---|---|
| records a second, elapsed | 56356 |
| records a second, in the engine | 56815 |
| bytes in a record | 912 |
| seconds to settle afterwards | 16.9 |
| CPU seconds to settle | 30.7 |
| written for each byte received, settled | 5.49 |
| files at the end | 373, 19447 MiB |
| memory at most | 3061 MiB |
| calls of merge operators | 94667797 |
| read | 118861825 found, 9778677 missing, digest f1689dfef207fc59 |
| contents | 196079605 pairs, digest 30c9c9a2e6c811a5 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 1626.6 s |
| of that, counted by Linux as waiting for a disk | 39.1 s |
| CPU time, all threads | 10169.4 s |
| `nvme2n1`: read, written | 88515, 465345 MiB |
| speed, both ways | 357 MB/s |
| requests | 3632 a second, 96 KiB each |
| busy | 20% of the time |
| queue depth while busy | 4.2 |
