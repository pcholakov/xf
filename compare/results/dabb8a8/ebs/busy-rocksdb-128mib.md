RocksDB, all phases: [("flushed bytes", 1108052799), ("compaction read bytes", 8940466834), ("compaction written bytes", 9447345156), ("write stall microseconds", 0), ("block cache hits", 4376644), ("block cache misses", 577469)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/busy-rocksdb-128mib.csv statistics=results/ebs/busy-rocksdb-128mib.txt records=400000 memory=128 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 669.4 | 204.8 | 4849.7 | 10223.6 | 19619.4 |
| begin | 50000 | 0.4 | 0.3 | 1.1 | 3.5 | 20.7 |
| `get` that finds a value | 573967 | 13.0 | 1.5 | 102.4 | 1048.6 | 2048.0 |
| `get` that finds none | 82025 | 63.1 | 7.4 | 966.7 | 1310.7 | 2126.4 |
| scan of a prefix | 127988 | 131.5 | 24.6 | 1114.1 | 1835.0 | 3114.2 |
| buffer the writes of a record | 400000 | 3.3 | 1.7 | 14.3 | 24.6 | 39.6 |
| commit | 50000 | 53.8 | 50.2 | 114.7 | 143.4 | 1749.1 |

Slowest transactions, in milliseconds, and the second they ended at: 19.6 at 0.0, 16.6 at 1.0, 16.3 at 0.4, 15.0 at 1.0, 15.0 at 0.2, 14.4 at 0.3, 14.2 at 0.2, 13.8 at 0.0, 13.7 at 0.8, 13.6 at 19.9.

| | fill | steady |
|---|---|---|
| seconds | 57.7 | 33.8 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 8229 MiB | 1623 MiB |
| written, as Linux sent to the disk | 8232 MiB | 1623 MiB |
| read from the disk | 1556 MiB | 1454 MiB |
| CPU seconds, all threads | 101.1 | 26.4 |
| slowest transaction, milliseconds | 17.2 | 19.6 |

| steady | |
|---|---|
| records a second, elapsed | 11832 |
| records a second, in the engine | 11951 |
| bytes in a record | 912 |
| seconds to settle afterwards | 3.3 |
| written for each byte received, settled | 5.29 |
| files at the end | 803 MiB |
| memory at most | 305 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 101.6 s |
| of that, counted by Linux as waiting for a disk | 24.8 s |
| CPU time, all threads | 132.7 s |
| `nvme1n1`: read, written | 3593, 10099 MiB |
| speed, both ways | 141 MB/s |
| requests | 965 a second, 143 KiB each |
| busy | 57% of the time |
| queue depth while busy | 3.1 |
