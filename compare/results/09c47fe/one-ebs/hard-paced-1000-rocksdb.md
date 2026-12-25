RocksDB, all phases: [("flushed bytes", 1866633418), ("compaction read bytes", 18292910126), ("compaction written bytes", 19051893517), ("write stall microseconds", 0), ("block cache hits", 4998634), ("block cache misses", 674224)]
rocksdb /mnt/ebs/xf-v4/store partitions=1 retained=200000 timeline=final/ebs/hard-paced-1000-rocksdb.csv random=100 batch=32 rate=1000 records=300000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 294656 | 129.9 | 13.6 | 88.1 | 2228.2 | 3604.5 | 6160.4 | 15506.4 |
| begin | 294656 | 0.4 | 0.4 | 0.5 | 1.2 | 4.9 | 7.8 | 164.5 |
| `get` that finds a value | 430450 | 14.6 | 2.5 | 19.5 | 60.4 | 1212.4 | 2228.2 | 5692.5 |
| `get` that finds none | 61566 | 77.4 | 17.4 | 38.9 | 1146.9 | 1900.5 | 3276.8 | 4130.0 |
| scan of a prefix | 96024 | 238.1 | 84.0 | 999.4 | 1540.1 | 2752.5 | 4456.4 | 9271.8 |
| buffer the writes of a record | 300000 | 3.2 | 1.7 | 6.4 | 14.6 | 25.1 | 35.8 | 40.1 |
| commit | 294656 | 11.0 | 6.1 | 24.1 | 48.1 | 71.7 | 368.6 | 1436.3 |
| record, from arrival to commit | 300000 | 245.9 | 71.7 | 573.4 | 2621.4 | 5767.2 | 17301.5 | 30257.0 |
| transaction of 128, while filling | 35944 | 2092.7 | 1540.1 | 3407.9 | 11272.2 | 18350.1 | 22544.4 | 24392.7 |

Slowest transactions, in milliseconds, and the second they ended at: 15.5 at 0.0, 15.3 at 0.0, 11.6 at 0.1, 10.7 at 265.9, 10.4 at 89.1, 9.3 at 265.3, 8.1 at 270.0, 8.1 at 265.3, 8.0 at 1.9, 7.9 at 1.7.

| | fill | steady |
|---|---|---|
| seconds | 83.7 | 300.0 |
| received, keys and values | 3973 MiB | 261 MiB |
| written, as the program asked | 17428 MiB | 2504 MiB |
| written, as Linux sent to the disk | 17432 MiB | 2505 MiB |
| read from the disk | 6022 MiB | 3111 MiB |
| CPU seconds, all threads | 150.5 | 31.8 |
| slowest transaction, milliseconds | 24.4 | 15.5 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 7841 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.1 |
| CPU seconds to settle | 0.1 |
| written for each byte received, settled | 9.68 |
| files at the end | 33, 1509 MiB |
| memory at most | 252 MiB |
| calls of merge operators | 2728608 |
| read | 742528 found, 61566 missing, digest 7b9ef71bdb771285 |
| contents | 8151965 pairs, digest 92f05902dba56a3d |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 398.1 s |
| of that, counted by Linux as waiting for a disk | 51.4 s |
| CPU time, all threads | 186.3 s |
| `nvme1n1`: read, written | 10235, 20005 MiB |
| speed, both ways | 80 MB/s |
| requests | 491 a second, 158 KiB each |
| busy | 29% of the time |
| queue depth while busy | 3.2 |
