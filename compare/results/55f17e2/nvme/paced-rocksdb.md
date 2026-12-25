RocksDB, all phases: [("flushed bytes", 1113831527), ("compaction read bytes", 10809134471), ("compaction written bytes", 11222314604), ("write stall microseconds", 0), ("block cache hits", 4776565), ("block cache misses", 739242)]
rocksdb /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/paced-rocksdb.csv statistics=results/nvme/paced-rocksdb.txt records=400000 batch=32 rate=4000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 380871 | 52.3 | 10.2 | 704.5 | 1212.4 | 4162.5 |
| begin | 380871 | 0.4 | 0.3 | 0.9 | 4.4 | 543.4 |
| `get` that finds a value | 573967 | 7.2 | 1.9 | 55.3 | 393.2 | 919.8 |
| `get` that finds none | 82025 | 31.6 | 22.0 | 368.6 | 475.1 | 1164.2 |
| scan of a prefix | 127988 | 69.3 | 33.8 | 434.2 | 671.7 | 1166.8 |
| buffer the writes of a record | 400000 | 2.7 | 1.4 | 12.0 | 18.4 | 107.1 |
| commit | 380871 | 8.2 | 4.6 | 36.9 | 59.4 | 1262.0 |
| record, from arrival to commit | 400000 | 141.6 | 67.6 | 1114.1 | 2293.8 | 6220.0 |

Slowest transactions, in milliseconds, and the second they ended at: 4.2 at 92.4, 3.3 at 92.1, 3.0 at 92.1, 2.8 at 93.7, 2.7 at 92.0, 2.6 at 0.1, 2.6 at 92.0, 2.6 at 92.3, 2.6 at 92.7, 2.6 at 91.9.

| | fill | steady |
|---|---|---|
| seconds | 53.1 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9758 MiB | 1991 MiB |
| written, as Linux sent to the disk | 9761 MiB | 1992 MiB |
| read from the disk | 1776 MiB | 1473 MiB |
| CPU seconds, all threads | 112.1 | 32.6 |
| slowest transaction, milliseconds | 6.8 | 4.2 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 20082 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.1 |
| CPU seconds to settle | 0.1 |
| written for each byte received, settled | 5.78 |
| files at the end | 21, 796 MiB |
| memory at most | 262 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 157.5 s |
| of that, counted by Linux as waiting for a disk | 6.5 s |
| CPU time, all threads | 147.6 s |
| `nvme2n1`: read, written | 3652, 11809 MiB |
| speed, both ways | 103 MB/s |
| requests | 1119 a second, 90 KiB each |
| busy | 10% of the time |
| queue depth while busy | 2.1 |
