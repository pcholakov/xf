RocksDB, all phases: [("flushed bytes", 4932245995), ("compaction read bytes", 110306521154), ("compaction written bytes", 111243508798), ("write stall microseconds", 0), ("block cache hits", 25337454), ("block cache misses", 5783179)]
rocksdb /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/long-hard-rocksdb.csv statistics=results/ebs/long-hard-rocksdb.txt records=8000000 batch=2 random=100

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4000000 | 322.8 | 24.1 | 3604.5 | 5505.0 | 14553.2 |
| begin | 4000000 | 0.3 | 0.2 | 1.1 | 1.5 | 570.2 |
| `get` that finds a value | 11506971 | 21.7 | 1.5 | 966.7 | 1245.2 | 14028.6 |
| `get` that finds none | 1613036 | 102.2 | 16.9 | 1179.6 | 1605.6 | 9912.0 |
| scan of a prefix | 2560008 | 307.7 | 81.9 | 1572.9 | 2359.3 | 9823.0 |
| buffer the writes of a record | 8000000 | 3.0 | 1.6 | 13.6 | 25.1 | 318.2 |
| commit | 4000000 | 15.8 | 12.0 | 53.2 | 71.7 | 1580.1 |

Slowest transactions, in milliseconds, and the second they ended at: 14.6 at 960.3, 14.2 at 960.3, 13.1 at 960.3, 12.2 at 389.4, 12.1 at 1122.1, 12.1 at 481.9, 11.7 at 389.9, 11.6 at 388.5, 11.6 at 388.9, 11.5 at 479.9.

| | fill | steady |
|---|---|---|
| seconds | 95.8 | 1300.5 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 17729 MiB | 91697 MiB |
| written, as Linux sent to the disk | 17733 MiB | 91710 MiB |
| read from the disk | 7567 MiB | 127875 MiB |
| CPU seconds, all threads | 131.2 | 898.9 |
| slowest transaction, milliseconds | 31.1 | 14.6 |

| steady | |
|---|---|
| records a second, elapsed | 6151 |
| records a second, in the engine | 6196 |
| bytes in a record | 912 |
| seconds to settle afterwards | 20.8 |
| CPU seconds to settle | 8.4 |
| written for each byte received, settled | 13.38 |
| files at the end | 31, 1485 MiB |
| memory at most | 260 MiB |
| calls of merge operators | 8237900 |
| read | 19826997 found, 1613036 missing, digest cc5fb5db24664927 |
| contents | 8186514 pairs, digest 77fb7136f8f488f6 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 1434.9 s |
| of that, counted by Linux as waiting for a disk | 691.0 s |
| CPU time, all threads | 1042.0 s |
| `nvme1n1`: read, written | 138212, 110997 MiB |
| speed, both ways | 182 MB/s |
| requests | 1562 a second, 114 KiB each |
| busy | 84% of the time |
| queue depth while busy | 2.6 |
