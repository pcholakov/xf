RocksDB, all phases: [("flushed bytes", 1107833856), ("compaction read bytes", 8996454179), ("compaction written bytes", 9498472530), ("write stall microseconds", 0), ("block cache hits", 4410311), ("block cache misses", 577886)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/paced-rocksdb-128mib.csv statistics=results/ebs/paced-rocksdb-128mib.txt records=400000 memory=128 batch=32 rate=4000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 307621 | 115.1 | 10.5 | 1966.1 | 8257.5 | 34914.2 |
| begin | 307621 | 0.4 | 0.3 | 0.9 | 3.8 | 245.0 |
| `get` that finds a value | 573967 | 11.4 | 1.9 | 50.2 | 1081.3 | 6325.8 |
| `get` that finds none | 82025 | 60.8 | 7.2 | 1032.2 | 1310.7 | 3305.3 |
| scan of a prefix | 127988 | 152.5 | 26.1 | 1179.6 | 1998.8 | 4588.6 |
| buffer the writes of a record | 400000 | 2.9 | 1.5 | 13.3 | 21.5 | 111.8 |
| commit | 307621 | 10.2 | 4.7 | 71.7 | 237.6 | 1640.0 |
| record, from arrival to commit | 400000 | 23649.3 | 73.7 | 687865.9 | 738197.5 | 738462.4 |

Slowest transactions, in milliseconds, and the second they ended at: 34.9 at 53.2, 28.3 at 53.5, 28.2 at 52.6, 28.0 at 53.5, 27.1 at 52.8, 26.8 at 53.5, 26.5 at 53.6, 26.0 at 52.7, 25.5 at 54.0, 25.2 at 54.9.

| | fill | steady |
|---|---|---|
| seconds | 55.6 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 7812 MiB | 2286 MiB |
| written, as Linux sent to the disk | 7815 MiB | 2286 MiB |
| read from the disk | 1057 MiB | 1736 MiB |
| CPU seconds, all threads | 100.2 | 33.6 |
| slowest transaction, milliseconds | 20.5 | 34.9 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 11298 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.2 |
| written for each byte received, settled | 6.62 |
| files at the end | 798 MiB |
| memory at most | 299 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 163.1 s |
| of that, counted by Linux as waiting for a disk | 23.4 s |
| CPU time, all threads | 136.8 s |
| `nvme1n1`: read, written | 3251, 10398 MiB |
| speed, both ways | 88 MB/s |
| requests | 636 a second, 135 KiB each |
| busy | 39% of the time |
| queue depth while busy | 2.9 |
