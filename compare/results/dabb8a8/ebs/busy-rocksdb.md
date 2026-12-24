RocksDB, all phases: [("flushed bytes", 1113760993), ("compaction read bytes", 10697309859), ("compaction written bytes", 11058503857), ("write stall microseconds", 0), ("block cache hits", 4828771), ("block cache misses", 742914)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/busy-rocksdb.csv statistics=results/ebs/busy-rocksdb.txt records=400000 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 617.4 | 229.4 | 3866.6 | 6160.4 | 22452.8 |
| begin | 50000 | 0.4 | 0.3 | 1.1 | 3.6 | 41.6 |
| `get` that finds a value | 573967 | 10.2 | 1.5 | 51.2 | 1015.8 | 5511.9 |
| `get` that finds none | 82025 | 51.3 | 19.5 | 950.3 | 1441.8 | 4612.4 |
| scan of a prefix | 127988 | 128.9 | 33.8 | 1114.1 | 1933.3 | 7393.8 |
| buffer the writes of a record | 400000 | 3.6 | 1.9 | 15.9 | 26.6 | 3906.7 |
| commit | 50000 | 56.3 | 51.2 | 120.8 | 335.9 | 3370.2 |

Slowest transactions, in milliseconds, and the second they ended at: 22.5 at 0.0, 13.0 at 0.0, 11.8 at 16.9, 9.8 at 0.1, 8.5 at 0.0, 8.3 at 1.7, 8.3 at 1.1, 8.1 at 22.5, 8.0 at 24.2, 8.0 at 0.5.

| | fill | steady |
|---|---|---|
| seconds | 59.1 | 31.2 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9531 MiB | 1549 MiB |
| written, as Linux sent to the disk | 9534 MiB | 1549 MiB |
| read from the disk | 1464 MiB | 1139 MiB |
| CPU seconds, all threads | 109.3 | 28.4 |
| slowest transaction, milliseconds | 18.0 | 22.5 |

| steady | |
|---|---|
| records a second, elapsed | 12805 |
| records a second, in the engine | 12958 |
| bytes in a record | 912 |
| seconds to settle afterwards | 8.1 |
| written for each byte received, settled | 5.98 |
| files at the end | 792 MiB |
| memory at most | 264 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 105.4 s |
| of that, counted by Linux as waiting for a disk | 21.6 s |
| CPU time, all threads | 145.4 s |
| `nvme1n1`: read, written | 3401, 11654 MiB |
| speed, both ways | 150 MB/s |
| requests | 928 a second, 158 KiB each |
| busy | 54% of the time |
| queue depth while busy | 3.4 |
