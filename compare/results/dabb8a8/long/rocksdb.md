RocksDB, all phases: [("flushed bytes", 1507811058), ("compaction read bytes", 18766641146), ("compaction written bytes", 19136955004), ("write stall microseconds", 0), ("block cache hits", 9148617), ("block cache misses", 1739980)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 batch=2 records=2000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 1000000 | 88.6 | 21.5 | 770.0 | 1245.2 | 20298.2 |
| begin | 1000000 | 0.2 | 0.2 | 0.7 | 1.1 | 468.5 |
| `get` that finds a value | 2872533 | 6.0 | 1.3 | 58.4 | 360.4 | 961.9 |
| `get` that finds none | 407481 | 26.1 | 18.9 | 319.5 | 450.6 | 1007.0 |
| scan of a prefix | 640024 | 66.6 | 44.0 | 417.8 | 606.2 | 20032.0 |
| buffer the writes of a record | 2000000 | 2.6 | 1.4 | 11.5 | 27.6 | 84.4 |
| commit | 1000000 | 12.6 | 10.8 | 43.0 | 63.5 | 1301.1 |

Slowest transactions, in milliseconds, and the second they ended at: 20.3 at 9.1, 3.6 at 14.9, 3.2 at 15.0, 3.1 at 14.9, 3.0 at 14.7, 2.9 at 14.9, 2.8 at 14.8, 2.8 at 14.7, 2.8 at 14.6, 2.7 at 14.7.

| | fill | steady |
|---|---|---|
| seconds | 56.2 | 90.2 |
| received, keys and values | 3973 MiB | 1740 MiB |
| written, as the program asked | 10350 MiB | 9162 MiB |
| written, as Linux sent to the disk | 10354 MiB | 9164 MiB |
| read from the disk | 2204 MiB | 9802 MiB |
| CPU seconds, all threads | 114.6 | 145.0 |
| slowest transaction, milliseconds | 5.8 | 20.3 |

| steady | |
|---|---|
| records a second, elapsed | 22166 |
| records a second, in the engine | 22577 |
| bytes in a record | 912 |
| seconds to settle afterwards | 2.0 |
| written for each byte received, settled | 5.37 |
| files at the end | 819 MiB |
| memory at most | 286 MiB |
| calls of merge operators | 3944402 |
| read | 4952611 found, 407481 missing, digest 58e1e75f727c3f5b |
| contents | 8169639 pairs, digest 81af51ea2349ed09 |
