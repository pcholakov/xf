RocksDB, all phases: [("flushed bytes", 1108004793), ("compaction read bytes", 9072942033), ("compaction written bytes", 9489562699), ("write stall microseconds", 0), ("block cache hits", 4381686), ("block cache misses", 578330)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/follower-rocksdb-128mib.csv statistics=results/nvme/follower-rocksdb-128mib.txt records=400000 memory=128 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 4987.4 | 4849.7 | 9437.2 | 10747.9 | 12186.3 |
| begin | 3125 | 1.8 | 1.4 | 7.0 | 14.6 | 419.9 |
| `get` that finds a value | 573967 | 5.3 | 1.4 | 46.1 | 319.5 | 831.0 |
| `get` that finds none | 82025 | 22.1 | 6.3 | 188.4 | 417.8 | 750.2 |
| scan of a prefix | 127988 | 53.7 | 24.1 | 385.0 | 557.1 | 981.7 |
| buffer the writes of a record | 400000 | 4.0 | 2.0 | 16.4 | 25.1 | 43.0 |
| commit | 3125 | 728.1 | 737.3 | 999.4 | 2162.7 | 2837.7 |

Slowest transactions, in milliseconds, and the second they ended at: 12.2 at 0.0, 11.6 at 6.1, 10.9 at 10.4, 10.6 at 6.5, 10.6 at 0.0, 10.4 at 6.1, 10.3 at 6.4, 10.3 at 9.8, 10.2 at 5.5, 10.2 at 6.4.

| | fill | steady |
|---|---|---|
| seconds | 49.8 | 15.8 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 7638 MiB | 1617 MiB |
| written, as Linux sent to the disk | 7641 MiB | 1617 MiB |
| read from the disk | 1194 MiB | 1317 MiB |
| CPU seconds, all threads | 96.3 | 24.7 |
| slowest transaction, milliseconds | 6.5 | 12.2 |

| steady | |
|---|---|
| records a second, elapsed | 25338 |
| records a second, in the engine | 25665 |
| bytes in a record | 912 |
| seconds to settle afterwards | 9.5 |
| written for each byte received, settled | 7.10 |
| files at the end | 781 MiB |
| memory at most | 320 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 80.8 s |
| of that, counted by Linux as waiting for a disk | 6.2 s |
| CPU time, all threads | 131.5 s |
| `nvme2n1`: read, written | 4136, 10138 MiB |
| speed, both ways | 185 MB/s |
| requests | 2107 a second, 86 KiB each |
| busy | 18% of the time |
| queue depth while busy | 2.2 |
