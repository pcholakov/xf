RocksDB, all phases: [("flushed bytes", 1107895788), ("compaction read bytes", 8937346787), ("compaction written bytes", 9447573484), ("write stall microseconds", 0), ("block cache hits", 4365805), ("block cache misses", 577086)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/typical-rocksdb-128mib.csv statistics=results/ebs/typical-rocksdb-128mib.txt records=400000 memory=128 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 176.5 | 23.0 | 2293.8 | 5111.8 | 11127.5 |
| begin | 200000 | 0.2 | 0.2 | 1.0 | 1.2 | 19.8 |
| `get` that finds a value | 573967 | 15.2 | 1.4 | 786.4 | 1081.3 | 3038.4 |
| `get` that finds none | 82025 | 66.4 | 7.7 | 966.7 | 1310.7 | 2902.5 |
| scan of a prefix | 127988 | 133.7 | 24.6 | 1114.1 | 1835.0 | 5379.7 |
| buffer the writes of a record | 400000 | 2.8 | 1.5 | 12.8 | 23.0 | 127.4 |
| commit | 200000 | 14.4 | 11.8 | 49.2 | 63.5 | 1732.0 |

Slowest transactions, in milliseconds, and the second they ended at: 11.1 at 20.5, 10.6 at 0.9, 10.5 at 0.8, 10.0 at 21.1, 9.5 at 0.3, 9.3 at 2.1, 9.3 at 21.8, 9.3 at 20.2, 9.2 at 23.0, 9.1 at 21.6.

| | fill | steady |
|---|---|---|
| seconds | 58.5 | 35.7 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 8229 MiB | 1636 MiB |
| written, as Linux sent to the disk | 8232 MiB | 1637 MiB |
| read from the disk | 1581 MiB | 1547 MiB |
| CPU seconds, all threads | 101.3 | 26.6 |
| slowest transaction, milliseconds | 20.3 | 11.1 |

| steady | |
|---|---|
| records a second, elapsed | 11213 |
| records a second, in the engine | 11332 |
| bytes in a record | 912 |
| seconds to settle afterwards | 3.1 |
| written for each byte received, settled | 5.29 |
| files at the end | 803 MiB |
| memory at most | 322 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 104.2 s |
| of that, counted by Linux as waiting for a disk | 26.6 s |
| CPU time, all threads | 133.0 s |
| `nvme1n1`: read, written | 3713, 10123 MiB |
| speed, both ways | 139 MB/s |
| requests | 994 a second, 137 KiB each |
| busy | 59% of the time |
| queue depth while busy | 3.0 |
