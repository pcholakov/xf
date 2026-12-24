RocksDB, all phases: [("flushed bytes", 1820105836), ("compaction read bytes", 16469408768), ("compaction written bytes", 17232991852), ("write stall microseconds", 187064), ("block cache hits", 4581890), ("block cache misses", 548787)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/slow-paced-rocksdb-uncompressed.csv statistics=results/ebs/slow-paced-rocksdb-uncompressed.txt records=400000 compression=0 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 96377 | 155.8 | 11.0 | 2555.9 | 3932.2 | 8822.5 |
| begin | 96377 | 0.4 | 0.3 | 1.1 | 4.2 | 16.4 |
| `get` that finds a value | 143465 | 34.3 | 2.0 | 1114.1 | 1376.3 | 2208.4 |
| `get` that finds none | 20536 | 130.6 | 18.4 | 1212.4 | 1802.2 | 3193.5 |
| scan of a prefix | 32020 | 195.0 | 22.5 | 1409.0 | 2293.8 | 3448.4 |
| buffer the writes of a record | 100000 | 2.7 | 1.4 | 12.3 | 14.8 | 34.1 |
| commit | 96377 | 9.0 | 4.9 | 38.9 | 60.4 | 1052.8 |
| record, from arrival to commit | 100000 | 310.8 | 67.6 | 3538.9 | 6160.4 | 15748.9 |

Slowest transactions, in milliseconds, and the second they ended at: 8.8 at 0.5, 7.4 at 0.5, 7.1 at 43.3, 6.9 at 43.6, 5.9 at 1.9, 5.6 at 49.6, 5.6 at 6.5, 5.5 at 5.8, 5.5 at 45.4, 5.5 at 39.3.

| | fill | steady |
|---|---|---|
| seconds | 69.5 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 17325 MiB | 814 MiB |
| written, as Linux sent to the disk | 17330 MiB | 814 MiB |
| read from the disk | 5994 MiB | 1156 MiB |
| CPU seconds, all threads | 90.3 | 5.8 |
| slowest transaction, milliseconds | 37.2 | 8.8 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 6658 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.2 |
| written for each byte received, settled | 9.74 |
| files at the end | 1559 MiB |
| memory at most | 235 MiB |
| calls of merge operators | 2585604 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 182.6 s |
| of that, counted by Linux as waiting for a disk | 35.1 s |
| CPU time, all threads | 99.3 s |
| `nvme1n1`: read, written | 8123, 18223 MiB |
| speed, both ways | 151 MB/s |
| requests | 899 a second, 164 KiB each |
| busy | 42% of the time |
| queue depth while busy | 4.1 |
