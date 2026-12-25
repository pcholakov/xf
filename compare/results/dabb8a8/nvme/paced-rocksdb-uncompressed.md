RocksDB, all phases: [("flushed bytes", 1943377821), ("compaction read bytes", 20253767096), ("compaction written bytes", 21141026746), ("write stall microseconds", 0), ("block cache hits", 5058322), ("block cache misses", 745847)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/paced-rocksdb-uncompressed.csv statistics=results/nvme/paced-rocksdb-uncompressed.txt records=400000 compression=0 batch=32 rate=4000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 369549 | 60.3 | 10.2 | 835.6 | 1540.1 | 4536.1 |
| begin | 369549 | 0.4 | 0.3 | 1.0 | 3.4 | 392.0 |
| `get` that finds a value | 573967 | 8.1 | 1.8 | 192.5 | 417.8 | 842.6 |
| `get` that finds none | 82025 | 32.5 | 17.4 | 385.0 | 516.1 | 906.9 |
| scan of a prefix | 127988 | 82.6 | 24.6 | 475.1 | 753.7 | 1064.7 |
| buffer the writes of a record | 400000 | 2.7 | 1.4 | 12.3 | 17.9 | 38.5 |
| commit | 369549 | 8.5 | 4.5 | 37.9 | 64.5 | 1258.9 |
| record, from arrival to commit | 400000 | 170.2 | 67.6 | 1474.6 | 3080.2 | 8982.2 |

Slowest transactions, in milliseconds, and the second they ended at: 4.5 at 0.5, 4.4 at 0.5, 4.0 at 0.1, 3.9 at 0.1, 3.7 at 0.2, 3.7 at 0.1, 3.6 at 34.4, 3.6 at 0.1, 3.5 at 0.1, 3.5 at 34.7.

| | fill | steady |
|---|---|---|
| seconds | 57.3 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 18975 MiB | 3014 MiB |
| written, as Linux sent to the disk | 18979 MiB | 3014 MiB |
| read from the disk | 7611 MiB | 4247 MiB |
| CPU seconds, all threads | 98.2 | 24.9 |
| slowest transaction, milliseconds | 6.7 | 4.5 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 17964 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.1 |
| written for each byte received, settled | 8.75 |
| files at the end | 1578 MiB |
| memory at most | 284 MiB |
| calls of merge operators | 2800069 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 163.3 s |
| of that, counted by Linux as waiting for a disk | 14.4 s |
| CPU time, all threads | 126.4 s |
| `nvme2n1`: read, written | 12998, 22073 MiB |
| speed, both ways | 225 MB/s |
| requests | 2357 a second, 93 KiB each |
| busy | 24% of the time |
| queue depth while busy | 2.2 |
