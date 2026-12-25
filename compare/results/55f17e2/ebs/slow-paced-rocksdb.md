RocksDB, all phases: [("flushed bytes", 1039927531), ("compaction read bytes", 9406847619), ("compaction written bytes", 9781334363), ("write stall microseconds", 0), ("block cache hits", 3929251), ("block cache misses", 566223)]
rocksdb /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/slow-paced-rocksdb.csv statistics=results/ebs/slow-paced-rocksdb.txt records=400000 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 98633 | 96.2 | 11.3 | 1966.1 | 3407.9 | 19184.2 |
| begin | 98633 | 0.4 | 0.4 | 1.1 | 4.2 | 129.7 |
| `get` that finds a value | 143465 | 23.1 | 2.0 | 950.3 | 1212.4 | 2718.8 |
| `get` that finds none | 20536 | 91.2 | 22.5 | 1081.3 | 1507.3 | 3145.7 |
| scan of a prefix | 32020 | 96.5 | 34.8 | 1032.2 | 1769.5 | 2934.0 |
| buffer the writes of a record | 100000 | 2.8 | 1.5 | 12.3 | 17.4 | 161.4 |
| commit | 98633 | 9.0 | 5.1 | 38.9 | 57.3 | 1175.3 |
| record, from arrival to commit | 100000 | 204.7 | 67.6 | 2424.8 | 6422.5 | 35779.7 |

Slowest transactions, in milliseconds, and the second they ended at: 19.2 at 0.0, 17.1 at 0.1, 16.7 at 0.1, 10.2 at 0.0, 9.5 at 0.1, 6.2 at 1.5, 6.2 at 0.5, 5.6 at 11.1, 5.3 at 0.1, 5.2 at 0.3.

| | fill | steady |
|---|---|---|
| seconds | 67.5 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 10251 MiB | 45 MiB |
| written, as Linux sent to the disk | 10254 MiB | 45 MiB |
| read from the disk | 2128 MiB | 206 MiB |
| CPU seconds, all threads | 116.4 | 4.9 |
| slowest transaction, milliseconds | 18.3 | 19.2 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 10534 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.2 |
| CPU seconds to settle | 0.2 |
| written for each byte received, settled | 0.82 |
| files at the end | 23, 819 MiB |
| memory at most | 260 MiB |
| calls of merge operators | 2585604 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 172.2 s |
| of that, counted by Linux as waiting for a disk | 14.5 s |
| CPU time, all threads | 124.4 s |
| `nvme1n1`: read, written | 2520, 10362 MiB |
| speed, both ways | 78 MB/s |
| requests | 428 a second, 179 KiB each |
| busy | 25% of the time |
| queue depth while busy | 3.7 |
