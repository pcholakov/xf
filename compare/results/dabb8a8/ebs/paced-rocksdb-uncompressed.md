RocksDB, all phases: [("flushed bytes", 1943374779), ("compaction read bytes", 19428950947), ("compaction written bytes", 20170928488), ("write stall microseconds", 85942), ("block cache hits", 5231364), ("block cache misses", 731971)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/paced-rocksdb-uncompressed.csv statistics=results/ebs/paced-rocksdb-uncompressed.txt records=400000 compression=0 batch=32 rate=4000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 270701 | 166.3 | 14.8 | 2424.8 | 9699.3 | 31180.7 |
| begin | 270701 | 0.6 | 0.4 | 2.8 | 4.9 | 51.4 |
| `get` that finds a value | 573967 | 15.8 | 2.2 | 737.3 | 1245.2 | 4036.2 |
| `get` that finds none | 82025 | 48.2 | 17.4 | 1048.6 | 1540.1 | 3840.1 |
| scan of a prefix | 127988 | 207.3 | 25.1 | 1605.6 | 2424.8 | 5856.7 |
| buffer the writes of a record | 400000 | 3.7 | 2.2 | 16.9 | 26.1 | 187.1 |
| commit | 270701 | 14.1 | 7.0 | 96.3 | 278.5 | 1661.9 |
| record, from arrival to commit | 400000 | 14334.9 | 104.4 | 436207.6 | 478150.7 | 501680.4 |

Slowest transactions, in milliseconds, and the second they ended at: 31.2 at 0.5, 29.8 at 83.5, 28.1 at 83.2, 26.4 at 83.2, 24.1 at 55.1, 23.9 at 82.9, 23.7 at 83.1, 23.7 at 84.8, 23.3 at 83.5, 23.0 at 84.2.

| | fill | steady |
|---|---|---|
| seconds | 82.5 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 17902 MiB | 1930 MiB |
| written, as Linux sent to the disk | 17907 MiB | 1930 MiB |
| read from the disk | 6389 MiB | 2950 MiB |
| CPU seconds, all threads | 99.3 | 25.6 |
| slowest transaction, milliseconds | 27.6 | 31.2 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 8884 |
| bytes in a record | 912 |
| seconds to settle afterwards | 15.0 |
| written for each byte received, settled | 9.17 |
| files at the end | 1550 MiB |
| memory at most | 240 MiB |
| calls of merge operators | 2800077 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 214.4 s |
| of that, counted by Linux as waiting for a disk | 31.8 s |
| CPU time, all threads | 133.1 s |
| `nvme1n1`: read, written | 11771, 21245 MiB |
| speed, both ways | 161 MB/s |
| requests | 1084 a second, 145 KiB each |
| busy | 58% of the time |
| queue depth while busy | 3.3 |
