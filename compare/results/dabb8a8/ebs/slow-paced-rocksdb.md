RocksDB, all phases: [("flushed bytes", 1039938893), ("compaction read bytes", 10180865324), ("compaction written bytes", 10533573374), ("write stall microseconds", 0), ("block cache hits", 3962195), ("block cache misses", 586791)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/slow-paced-rocksdb.csv statistics=results/ebs/slow-paced-rocksdb.txt records=400000 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 98946 | 104.4 | 11.0 | 1900.5 | 2752.5 | 12476.0 |
| begin | 98946 | 0.4 | 0.3 | 1.2 | 4.4 | 924.3 |
| `get` that finds a value | 143465 | 18.8 | 2.0 | 884.7 | 1179.6 | 2720.2 |
| `get` that finds none | 20536 | 106.3 | 22.5 | 1081.3 | 1802.2 | 6169.0 |
| scan of a prefix | 32020 | 133.0 | 38.9 | 1114.1 | 1966.1 | 4857.2 |
| buffer the writes of a record | 100000 | 2.7 | 1.4 | 12.5 | 23.6 | 33.7 |
| commit | 98946 | 8.9 | 4.9 | 38.9 | 57.3 | 1323.5 |
| record, from arrival to commit | 100000 | 193.5 | 67.6 | 2162.7 | 3866.6 | 22804.7 |

Slowest transactions, in milliseconds, and the second they ended at: 12.5 at 0.0, 10.4 at 0.0, 7.9 at 0.0, 6.3 at 10.1, 6.2 at 0.0, 6.0 at 21.5, 5.2 at 0.1, 5.0 at 4.7, 5.0 at 0.0, 4.7 at 5.3.

| | fill | steady |
|---|---|---|
| seconds | 59.6 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 10085 MiB | 952 MiB |
| written, as Linux sent to the disk | 10088 MiB | 952 MiB |
| read from the disk | 1642 MiB | 637 MiB |
| CPU seconds, all threads | 109.0 | 11.7 |
| slowest transaction, milliseconds | 26.4 | 12.5 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 9680 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.1 |
| written for each byte received, settled | 10.98 |
| files at the end | 783 MiB |
| memory at most | 265 MiB |
| calls of merge operators | 2585604 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 166.9 s |
| of that, counted by Linux as waiting for a disk | 17.4 s |
| CPU time, all threads | 123.5 s |
| `nvme1n1`: read, written | 2804, 11080 MiB |
| speed, both ways | 87 MB/s |
| requests | 465 a second, 183 KiB each |
| busy | 29% of the time |
| queue depth while busy | 3.6 |
