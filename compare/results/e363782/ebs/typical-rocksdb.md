RocksDB, all phases: [("flushed bytes", 1113784832), ("compaction read bytes", 11141912333), ("compaction written bytes", 11529279857), ("write stall microseconds", 0), ("block cache hits", 4712887), ("block cache misses", 758600)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-after/ebs/typical-rocksdb.csv statistics=results-after/ebs/typical-rocksdb.txt records=400000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 149.9 | 22.0 | 2228.2 | 4849.7 | 12166.8 |
| begin | 200000 | 0.2 | 0.2 | 1.1 | 1.2 | 23.2 |
| `get` that finds a value | 573967 | 13.2 | 1.4 | 60.4 | 1114.1 | 2324.4 |
| `get` that finds none | 82025 | 51.3 | 18.9 | 1032.2 | 1310.7 | 3049.5 |
| scan of a prefix | 127988 | 112.2 | 28.2 | 1146.9 | 1998.8 | 3420.9 |
| buffer the writes of a record | 400000 | 2.8 | 1.5 | 12.8 | 24.1 | 94.3 |
| commit | 200000 | 13.3 | 11.0 | 47.1 | 64.5 | 1144.1 |

Slowest transactions, in milliseconds, and the second they ended at: 12.2 at 22.8, 10.4 at 22.2, 10.2 at 22.5, 10.0 at 22.4, 9.9 at 23.3, 9.5 at 22.7, 8.0 at 23.7, 8.0 at 21.9, 7.7 at 28.8, 7.4 at 23.0.

| | fill | steady |
|---|---|---|
| seconds | 69.1 | 30.3 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10134 MiB | 1674 MiB |
| written, as Linux sent to the disk | 10138 MiB | 1674 MiB |
| read from the disk | 2117 MiB | 1375 MiB |
| CPU seconds, all threads | 113.7 | 27.2 |
| slowest transaction, milliseconds | 20.7 | 12.2 |

| steady | |
|---|---|
| records a second, elapsed | 13181 |
| records a second, in the engine | 13344 |
| bytes in a record | 912 |
| seconds to settle afterwards | 4.5 |
| written for each byte received, settled | 5.54 |
| files at the end | 796 MiB |
| memory at most | 260 MiB |
| calls of merge operators | 2800091 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 110.3 s |
| of that, counted by Linux as waiting for a disk | 23.9 s |
| CPU time, all threads | 146.6 s |
| `nvme1n1`: read, written | 4084, 12102 MiB |
| speed, both ways | 154 MB/s |
| requests | 944 a second, 159 KiB each |
| busy | 55% of the time |
| queue depth while busy | 3.3 |
