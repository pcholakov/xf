RocksDB, all phases: [("flushed bytes", 1107907400), ("compaction read bytes", 8951663683), ("compaction written bytes", 9441424895), ("write stall microseconds", 0), ("block cache hits", 4328400), ("block cache misses", 575751)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/busy-rocksdb-128mib.csv statistics=results/nvme/busy-rocksdb-128mib.txt records=400000 memory=128 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 312.6 | 192.5 | 1507.3 | 2818.0 | 4776.8 |
| begin | 50000 | 0.3 | 0.2 | 0.9 | 4.0 | 174.3 |
| `get` that finds a value | 573967 | 5.6 | 1.4 | 52.2 | 327.7 | 1104.7 |
| `get` that finds none | 82025 | 20.8 | 5.4 | 176.1 | 409.6 | 792.8 |
| scan of a prefix | 127988 | 54.4 | 23.6 | 385.0 | 524.3 | 1005.5 |
| buffer the writes of a record | 400000 | 3.1 | 1.7 | 12.3 | 21.5 | 121.7 |
| commit | 50000 | 50.1 | 47.1 | 104.4 | 135.2 | 1759.5 |

Slowest transactions, in milliseconds, and the second they ended at: 4.8 at 12.9, 4.5 at 0.3, 4.2 at 13.0, 4.2 at 13.2, 4.2 at 0.1, 4.2 at 12.7, 4.1 at 0.3, 4.1 at 0.1, 4.0 at 0.1, 4.0 at 12.8.

| | fill | steady |
|---|---|---|
| seconds | 51.5 | 15.9 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 8260 MiB | 1338 MiB |
| written, as Linux sent to the disk | 8262 MiB | 1338 MiB |
| read from the disk | 1511 MiB | 1413 MiB |
| CPU seconds, all threads | 100.6 | 23.0 |
| slowest transaction, milliseconds | 7.0 | 4.8 |

| steady | |
|---|---|
| records a second, elapsed | 25135 |
| records a second, in the engine | 25593 |
| bytes in a record | 912 |
| seconds to settle afterwards | 5.1 |
| written for each byte received, settled | 5.18 |
| files at the end | 798 MiB |
| memory at most | 329 MiB |
| calls of merge operators | 2800092 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 78.3 s |
| of that, counted by Linux as waiting for a disk | 5.7 s |
| CPU time, all threads | 131.0 s |
| `nvme2n1`: read, written | 4083, 10092 MiB |
| speed, both ways | 190 MB/s |
| requests | 2174 a second, 85 KiB each |
| busy | 18% of the time |
| queue depth while busy | 2.2 |
