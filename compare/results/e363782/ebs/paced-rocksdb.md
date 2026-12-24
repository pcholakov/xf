RocksDB, all phases: [("flushed bytes", 1113827733), ("compaction read bytes", 9791060829), ("compaction written bytes", 10166012926), ("write stall microseconds", 0), ("block cache hits", 4702226), ("block cache misses", 714304)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-after/ebs/paced-rocksdb.csv statistics=results-after/ebs/paced-rocksdb.txt records=400000 batch=32 rate=4000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 340744 | 82.3 | 10.0 | 1278.0 | 3407.9 | 37735.8 |
| begin | 340744 | 0.4 | 0.3 | 0.8 | 3.5 | 1123.9 |
| `get` that finds a value | 573967 | 8.2 | 1.8 | 42.0 | 1015.8 | 2412.6 |
| `get` that finds none | 82025 | 36.9 | 21.0 | 950.3 | 1245.2 | 2241.9 |
| scan of a prefix | 127988 | 126.4 | 32.8 | 1081.3 | 1835.0 | 4178.9 |
| buffer the writes of a record | 400000 | 2.7 | 1.5 | 12.3 | 19.5 | 435.4 |
| commit | 340744 | 8.6 | 4.4 | 50.2 | 129.0 | 1230.2 |
| record, from arrival to commit | 400000 | 1884.1 | 69.6 | 61866.0 | 192938.0 | 205301.5 |

Slowest transactions, in milliseconds, and the second they ended at: 37.7 at 0.1, 26.5 at 0.1, 25.6 at 0.1, 21.8 at 0.1, 20.6 at 0.2, 20.3 at 0.3, 20.0 at 0.2, 19.8 at 0.6, 18.2 at 0.3, 18.0 at 0.2.

| | fill | steady |
|---|---|---|
| seconds | 59.5 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9620 MiB | 1136 MiB |
| written, as Linux sent to the disk | 9624 MiB | 1137 MiB |
| read from the disk | 1557 MiB | 874 MiB |
| CPU seconds, all threads | 109.8 | 26.0 |
| slowest transaction, milliseconds | 18.4 | 37.7 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 14262 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.1 |
| written for each byte received, settled | 3.28 |
| files at the end | 828 MiB |
| memory at most | 262 MiB |
| calls of merge operators | 2800090 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 167.2 s |
| of that, counted by Linux as waiting for a disk | 20.4 s |
| CPU time, all threads | 138.9 s |
| `nvme1n1`: read, written | 2942, 10802 MiB |
| speed, both ways | 86 MB/s |
| requests | 526 a second, 160 KiB each |
| busy | 32% of the time |
| queue depth while busy | 3.3 |
