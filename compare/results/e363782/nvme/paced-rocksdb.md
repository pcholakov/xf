RocksDB, all phases: [("flushed bytes", 1113830206), ("compaction read bytes", 10905378586), ("compaction written bytes", 11330413891), ("write stall microseconds", 0), ("block cache hits", 4751457), ("block cache misses", 741201)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results-after/nvme/paced-rocksdb.csv statistics=results-after/nvme/paced-rocksdb.txt records=400000 batch=32 rate=4000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 382109 | 51.1 | 10.2 | 688.1 | 1081.3 | 3605.4 |
| begin | 382109 | 0.4 | 0.3 | 0.9 | 3.8 | 597.5 |
| `get` that finds a value | 573967 | 7.1 | 1.8 | 53.2 | 385.0 | 918.5 |
| `get` that finds none | 82025 | 30.8 | 22.0 | 360.4 | 458.8 | 1611.4 |
| scan of a prefix | 127988 | 68.0 | 33.8 | 426.0 | 671.7 | 2122.4 |
| buffer the writes of a record | 400000 | 2.7 | 1.4 | 11.8 | 18.4 | 526.2 |
| commit | 382109 | 8.0 | 4.5 | 35.8 | 55.3 | 1130.3 |
| record, from arrival to commit | 400000 | 135.4 | 67.6 | 999.4 | 1769.5 | 6283.9 |

Slowest transactions, in milliseconds, and the second they ended at: 3.6 at 0.0, 2.8 at 0.0, 2.6 at 0.5, 2.1 at 51.0, 2.0 at 0.4, 2.0 at 0.1, 1.9 at 98.4, 1.8 at 2.7, 1.8 at 48.6, 1.8 at 10.5.

| | fill | steady |
|---|---|---|
| seconds | 53.7 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9762 MiB | 2090 MiB |
| written, as Linux sent to the disk | 9765 MiB | 2091 MiB |
| read from the disk | 1817 MiB | 1500 MiB |
| CPU seconds, all threads | 112.0 | 33.1 |
| slowest transaction, milliseconds | 6.6 | 3.6 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 20491 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.1 |
| written for each byte received, settled | 6.06 |
| files at the end | 796 MiB |
| memory at most | 257 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 158.2 s |
| of that, counted by Linux as waiting for a disk | 7.9 s |
| CPU time, all threads | 148.1 s |
| `nvme2n1`: read, written | 3711, 11912 MiB |
| speed, both ways | 104 MB/s |
| requests | 1126 a second, 90 KiB each |
| busy | 10% of the time |
| queue depth while busy | 2.1 |
