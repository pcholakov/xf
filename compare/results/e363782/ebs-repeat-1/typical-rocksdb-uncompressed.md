RocksDB, all phases: [("flushed bytes", 1943379366), ("compaction read bytes", 18777188049), ("compaction written bytes", 19588584442), ("write stall microseconds", 54683), ("block cache hits", 5144182), ("block cache misses", 719802)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-long/ebs-repeat-1/typical-rocksdb-uncompressed.csv statistics=results-long/ebs-repeat-1/typical-rocksdb-uncompressed.txt records=400000 compression=0 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 224.6 | 23.0 | 2555.9 | 4849.7 | 10044.1 |
| begin | 200000 | 0.3 | 0.2 | 1.0 | 1.5 | 45.2 |
| `get` that finds a value | 573967 | 11.1 | 1.4 | 42.0 | 1146.9 | 2904.6 |
| `get` that finds none | 82025 | 32.0 | 15.6 | 983.0 | 1278.0 | 3286.4 |
| scan of a prefix | 127988 | 248.1 | 24.1 | 1507.3 | 2424.8 | 5181.5 |
| buffer the writes of a record | 400000 | 3.0 | 1.6 | 13.3 | 25.1 | 50.4 |
| commit | 200000 | 14.7 | 11.5 | 50.2 | 67.6 | 1212.3 |

Slowest transactions, in milliseconds, and the second they ended at: 10.0 at 17.7, 9.7 at 18.5, 8.9 at 18.7, 8.8 at 34.0, 8.5 at 35.7, 8.3 at 33.8, 8.2 at 17.7, 8.2 at 20.1, 8.0 at 33.6, 7.9 at 36.3.

| | fill | steady |
|---|---|---|
| seconds | 78.0 | 45.3 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 18000 MiB | 2532 MiB |
| written, as Linux sent to the disk | 18004 MiB | 2533 MiB |
| read from the disk | 6191 MiB | 3537 MiB |
| CPU seconds, all threads | 94.7 | 21.2 |
| slowest transaction, milliseconds | 36.1 | 10.0 |

| steady | |
|---|---|
| records a second, elapsed | 8821 |
| records a second, in the engine | 8906 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.29 |
| files at the end | 1595 MiB |
| memory at most | 235 MiB |
| calls of merge operators | 2800083 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 137.4 s |
| of that, counted by Linux as waiting for a disk | 49.4 s |
| CPU time, all threads | 119.3 s |
| `nvme1n1`: read, written | 10791, 20593 MiB |
| speed, both ways | 240 MB/s |
| requests | 1518 a second, 154 KiB each |
| busy | 76% of the time |
| queue depth while busy | 3.7 |
