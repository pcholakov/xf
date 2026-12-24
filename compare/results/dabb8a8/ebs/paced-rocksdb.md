RocksDB, all phases: [("flushed bytes", 1113779367), ("compaction read bytes", 10746962871), ("compaction written bytes", 11136733765), ("write stall microseconds", 0), ("block cache hits", 4779975), ("block cache misses", 743257)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/paced-rocksdb.csv statistics=results/ebs/paced-rocksdb.txt records=400000 batch=32 rate=4000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 301378 | 125.9 | 11.3 | 2162.7 | 7340.0 | 23477.0 |
| begin | 301378 | 0.4 | 0.3 | 1.8 | 4.0 | 413.0 |
| `get` that finds a value | 573967 | 12.9 | 1.9 | 57.3 | 1114.1 | 2140.7 |
| `get` that finds none | 82025 | 71.0 | 21.5 | 1081.3 | 1474.6 | 3863.1 |
| scan of a prefix | 127988 | 157.4 | 38.9 | 1179.6 | 2064.4 | 5913.9 |
| buffer the writes of a record | 400000 | 3.1 | 1.6 | 13.8 | 24.1 | 61.5 |
| commit | 301378 | 10.6 | 4.9 | 73.7 | 213.0 | 1262.1 |
| record, from arrival to commit | 400000 | 1670.5 | 77.8 | 36700.2 | 55574.5 | 64505.4 |

Slowest transactions, in milliseconds, and the second they ended at: 23.5 at 0.5, 19.1 at 49.7, 17.7 at 94.6, 17.5 at 0.2, 17.1 at 0.6, 16.6 at 0.0, 16.3 at 49.2, 16.1 at 50.1, 15.9 at 49.5, 15.8 at 96.2.

| | fill | steady |
|---|---|---|
| seconds | 61.0 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9577 MiB | 2087 MiB |
| written, as Linux sent to the disk | 9580 MiB | 2088 MiB |
| read from the disk | 1499 MiB | 1640 MiB |
| CPU seconds, all threads | 113.7 | 34.5 |
| slowest transaction, milliseconds | 23.3 | 23.5 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 10545 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.2 |
| written for each byte received, settled | 6.06 |
| files at the end | 799 MiB |
| memory at most | 264 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 167.2 s |
| of that, counted by Linux as waiting for a disk | 22.4 s |
| CPU time, all threads | 151.2 s |
| `nvme1n1`: read, written | 3490, 11729 MiB |
| speed, both ways | 95 MB/s |
| requests | 622 a second, 150 KiB each |
| busy | 38% of the time |
| queue depth while busy | 3.1 |
