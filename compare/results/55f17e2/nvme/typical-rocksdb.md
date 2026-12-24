RocksDB, all phases: [("flushed bytes", 1113815369), ("compaction read bytes", 10940566397), ("compaction written bytes", 11346524415), ("write stall microseconds", 0), ("block cache hits", 4845104), ("block cache misses", 744894)]
rocksdb /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/typical-rocksdb.csv statistics=results/nvme/typical-rocksdb.txt records=400000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 78.2 | 21.5 | 671.7 | 1048.6 | 2026.5 |
| begin | 200000 | 0.2 | 0.2 | 0.7 | 1.0 | 19.3 |
| `get` that finds a value | 573967 | 5.4 | 1.3 | 44.0 | 303.1 | 664.5 |
| `get` that finds none | 82025 | 22.5 | 18.9 | 176.1 | 401.4 | 712.6 |
| scan of a prefix | 127988 | 55.7 | 27.6 | 376.8 | 516.1 | 945.2 |
| buffer the writes of a record | 400000 | 2.6 | 1.5 | 11.0 | 20.5 | 125.2 |
| commit | 200000 | 12.4 | 11.0 | 38.9 | 53.2 | 1256.2 |

Slowest transactions, in milliseconds, and the second they ended at: 2.0 at 1.1, 1.8 at 1.2, 1.8 at 14.5, 1.7 at 14.4, 1.7 at 14.5, 1.7 at 14.1, 1.7 at 4.8, 1.7 at 2.3, 1.6 at 0.4, 1.6 at 14.6.

| | fill | steady |
|---|---|---|
| seconds | 53.2 | 16.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9812 MiB | 1463 MiB |
| written, as Linux sent to the disk | 9815 MiB | 1463 MiB |
| read from the disk | 1811 MiB | 1168 MiB |
| CPU seconds, all threads | 112.9 | 24.1 |
| slowest transaction, milliseconds | 5.9 | 2.0 |

| steady | |
|---|---|
| records a second, elapsed | 25052 |
| records a second, in the engine | 25573 |
| bytes in a record | 912 |
| seconds to settle afterwards | 6.4 |
| CPU seconds to settle | 5.3 |
| written for each byte received, settled | 5.96 |
| files at the end | 22, 792 MiB |
| memory at most | 267 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 79.8 s |
| of that, counted by Linux as waiting for a disk | 4.7 s |
| CPU time, all threads | 145.1 s |
| `nvme2n1`: read, written | 3787, 11927 MiB |
| speed, both ways | 206 MB/s |
| requests | 2241 a second, 90 KiB each |
| busy | 17% of the time |
| queue depth while busy | 2.4 |
