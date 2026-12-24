RocksDB, all phases: [("flushed bytes", 1113760579), ("compaction read bytes", 11036960859), ("compaction written bytes", 11450044922), ("write stall microseconds", 0), ("block cache hits", 4790333), ("block cache misses", 748287)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results-after/nvme/busy-rocksdb.csv statistics=results-after/nvme/busy-rocksdb.txt records=400000 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 295.4 | 200.7 | 1278.0 | 1998.8 | 4186.3 |
| begin | 50000 | 0.3 | 0.3 | 1.0 | 1.5 | 16.8 |
| `get` that finds a value | 573967 | 5.4 | 1.3 | 47.1 | 311.3 | 817.5 |
| `get` that finds none | 82025 | 21.6 | 17.4 | 180.2 | 393.2 | 656.2 |
| scan of a prefix | 127988 | 50.0 | 26.1 | 352.3 | 491.5 | 812.2 |
| buffer the writes of a record | 400000 | 3.0 | 1.6 | 11.8 | 21.5 | 51.7 |
| commit | 50000 | 45.2 | 43.0 | 94.2 | 147.5 | 1213.7 |

Slowest transactions, in milliseconds, and the second they ended at: 4.2 at 0.5, 3.0 at 14.7, 2.8 at 13.9, 2.8 at 0.6, 2.7 at 14.3, 2.7 at 0.0, 2.6 at 13.9, 2.6 at 0.1, 2.6 at 0.2, 2.5 at 14.5.

| | fill | steady |
|---|---|---|
| seconds | 52.1 | 15.1 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9805 MiB | 1466 MiB |
| written, as Linux sent to the disk | 9808 MiB | 1466 MiB |
| read from the disk | 1826 MiB | 1032 MiB |
| CPU seconds, all threads | 109.4 | 23.1 |
| slowest transaction, milliseconds | 6.6 | 4.2 |

| steady | |
|---|---|
| records a second, elapsed | 26570 |
| records a second, in the engine | 27084 |
| bytes in a record | 912 |
| seconds to settle afterwards | 7.5 |
| written for each byte received, settled | 6.27 |
| files at the end | 788 MiB |
| memory at most | 254 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 78.7 s |
| of that, counted by Linux as waiting for a disk | 4.7 s |
| CPU time, all threads | 141.1 s |
| `nvme2n1`: read, written | 3841, 12025 MiB |
| speed, both ways | 212 MB/s |
| requests | 2273 a second, 91 KiB each |
| busy | 17% of the time |
| queue depth while busy | 2.5 |
