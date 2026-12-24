RocksDB, all phases: [("flushed bytes", 2985031073), ("compaction read bytes", 52671132551), ("compaction written bytes", 53214369041), ("write stall microseconds", 0), ("block cache hits", 22575181), ("block cache misses", 5563741)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-long/ebs/long-rocksdb.csv statistics=results-long/ebs/long-rocksdb.txt records=8000000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4000000 | 205.2 | 23.0 | 2228.2 | 3407.9 | 35234.8 |
| begin | 4000000 | 0.3 | 0.2 | 1.0 | 1.2 | 662.7 |
| `get` that finds a value | 11506971 | 14.2 | 1.4 | 704.5 | 1081.3 | 7429.2 |
| `get` that finds none | 1613036 | 81.0 | 20.0 | 1032.2 | 1343.5 | 9810.9 |
| scan of a prefix | 2560008 | 173.4 | 48.1 | 1179.6 | 1966.1 | 34215.0 |
| buffer the writes of a record | 8000000 | 2.9 | 1.5 | 13.3 | 24.6 | 126.6 |
| commit | 4000000 | 14.4 | 11.5 | 49.2 | 65.5 | 1353.8 |

Slowest transactions, in milliseconds, and the second they ended at: 35.2 at 562.6, 11.5 at 21.0, 10.9 at 21.9, 10.6 at 212.2, 10.5 at 567.9, 10.0 at 22.0, 10.0 at 21.7, 9.9 at 604.3, 9.8 at 193.6, 9.8 at 277.1.

| | fill | steady |
|---|---|---|
| seconds | 69.5 | 829.2 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 10139 MiB | 43106 MiB |
| written, as Linux sent to the disk | 10142 MiB | 43114 MiB |
| read from the disk | 2093 MiB | 41170 MiB |
| CPU seconds, all threads | 115.0 | 676.9 |
| slowest transaction, milliseconds | 16.2 | 35.2 |

| steady | |
|---|---|
| records a second, elapsed | 9648 |
| records a second, in the engine | 9746 |
| bytes in a record | 912 |
| seconds to settle afterwards | 5.3 |
| CPU seconds to settle | 3.6 |
| written for each byte received, settled | 6.25 |
| files at the end | 807 MiB |
| memory at most | 258 MiB |
| calls of merge operators | 8235047 |
| read | 19826997 found, 1613036 missing, digest 8cf16ab7b9052145 |
| contents | 8186514 pairs, digest 07a36107ce42a532 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 910.8 s |
| of that, counted by Linux as waiting for a disk | 382.8 s |
| CPU time, all threads | 798.4 s |
| `nvme1n1`: read, written | 43896, 53735 MiB |
| speed, both ways | 112 MB/s |
| requests | 1249 a second, 88 KiB each |
| busy | 70% of the time |
| queue depth while busy | 2.3 |
