RocksDB, all phases: [("flushed bytes", 36039945033), ("compaction read bytes", 112949704839), ("compaction written bytes", 102119249095), ("write stall microseconds", 1952968085), ("block cache hits", 187409679), ("block cache misses", 36310893)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-full-rocksdb-split2.csv split=2 batch=2 records=2000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 24000000 | 205.9 | 38.9 | 3604.5 | 7733.2 | 31438.5 |
| begin | 24000000 | 0.5 | 0.2 | 0.9 | 1.6 | 11025.3 |
| `get` that finds a value | 68941437 | 16.2 | 2.3 | 94.2 | 3145.7 | 30928.3 |
| `get` that finds none | 9778677 | 71.7 | 34.8 | 622.6 | 6160.4 | 28149.1 |
| scan of a prefix | 15360184 | 134.0 | 69.6 | 3145.7 | 6291.5 | 29142.6 |
| buffer the writes of a record | 48000000 | 6.3 | 2.4 | 17.4 | 33.8 | 12037.4 |
| commit | 24000000 | 31.6 | 18.4 | 63.5 | 3080.2 | 23634.8 |

Slowest transactions, in milliseconds, and the second they ended at: 25.3 at 10.5, 22.5 at 62.5, 20.7 at 53.1, 20.4 at 16.6, 19.7 at 73.0, 19.7 at 171.2, 19.6 at 146.0, 19.3 at 2.7, 19.2 at 195.5, 19.1 at 13.0.

| | fill | steady |
|---|---|---|
| seconds | 415.4 | 212.9 |
| received, keys and values | 95359 MiB | 41752 MiB |
| written, as the program asked | 77840 MiB | 22560 MiB |
| written, as Linux sent to the disk | 77870 MiB | 22578 MiB |
| read from the disk | 1855 MiB | 1876 MiB |
| CPU seconds, all threads | 2770.3 | 3289.3 |
| slowest transaction, milliseconds | 698.9 | 31.4 |

| steady | |
|---|---|
| records a second, elapsed | 225470 |
| records a second, in the engine | 233110 |
| bytes in a record | 912 |
| seconds to settle afterwards | 296.2 |
| CPU seconds to settle | 256.5 |
| written for each byte received, settled | 1.29 |
| files at the end | 600, 19816 MiB |
| memory at most | 3186 MiB |
| calls of merge operators | 94717998 |
| read | 118861825 found, 9778677 missing, digest f1689dfef207fc59 |
| contents | 196079605 pairs, digest 30c9c9a2e6c811a5 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 988.4 s |
| of that, counted by Linux as waiting for a disk | 42.7 s |
| CPU time, all threads | 6377.8 s |
| `nvme2n1`: read, written | 18252, 132672 MiB |
| speed, both ways | 160 MB/s |
| requests | 1427 a second, 110 KiB each |
| busy | 7% of the time |
| queue depth while busy | 3.8 |
