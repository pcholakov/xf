RocksDB, all phases: [("flushed bytes", 1113791325), ("compaction read bytes", 11232718142), ("compaction written bytes", 11587583521), ("write stall microseconds", 0), ("block cache hits", 4764251), ("block cache misses", 761182)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-long/ebs-repeat-2/busy-rocksdb.csv statistics=results-long/ebs-repeat-2/busy-rocksdb.txt records=400000 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 503.0 | 196.6 | 4063.2 | 8912.9 | 16109.0 |
| begin | 50000 | 0.4 | 0.3 | 1.1 | 3.7 | 22.4 |
| `get` that finds a value | 573967 | 10.4 | 1.4 | 49.2 | 1032.2 | 11891.7 |
| `get` that finds none | 82025 | 38.8 | 17.9 | 933.9 | 1212.4 | 3503.8 |
| scan of a prefix | 127988 | 95.9 | 27.1 | 1032.2 | 1736.7 | 6817.2 |
| buffer the writes of a record | 400000 | 3.2 | 1.7 | 13.8 | 24.6 | 109.9 |
| commit | 50000 | 48.5 | 45.1 | 104.4 | 155.6 | 1234.0 |

Slowest transactions, in milliseconds, and the second they ended at: 16.1 at 22.6, 15.7 at 0.0, 15.1 at 22.1, 14.4 at 22.2, 14.1 at 22.5, 13.7 at 0.0, 12.5 at 0.0, 12.2 at 2.3, 12.1 at 23.1, 11.8 at 23.2.

| | fill | steady |
|---|---|---|
| seconds | 66.4 | 25.5 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10172 MiB | 1357 MiB |
| written, as Linux sent to the disk | 10175 MiB | 1358 MiB |
| read from the disk | 2153 MiB | 994 MiB |
| CPU seconds, all threads | 114.0 | 24.4 |
| slowest transaction, milliseconds | 17.9 | 16.1 |

| steady | |
|---|---|
| records a second, elapsed | 15704 |
| records a second, in the engine | 15905 |
| bytes in a record | 912 |
| seconds to settle afterwards | 10.4 |
| CPU seconds to settle | 5.4 |
| written for each byte received, settled | 5.59 |
| files at the end | 788 MiB |
| memory at most | 272 MiB |
| calls of merge operators | 2800094 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 108.5 s |
| of that, counted by Linux as waiting for a disk | 25.3 s |
| CPU time, all threads | 146.6 s |
| `nvme1n1`: read, written | 4103, 12158 MiB |
| speed, both ways | 157 MB/s |
| requests | 927 a second, 166 KiB each |
| busy | 54% of the time |
| queue depth while busy | 3.4 |
