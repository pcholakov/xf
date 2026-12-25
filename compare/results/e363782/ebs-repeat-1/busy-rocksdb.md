RocksDB, all phases: [("flushed bytes", 1113806336), ("compaction read bytes", 11954665505), ("compaction written bytes", 12354839851), ("write stall microseconds", 0), ("block cache hits", 4771099), ("block cache misses", 779376)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-long/ebs-repeat-1/busy-rocksdb.csv statistics=results-long/ebs-repeat-1/busy-rocksdb.txt records=400000 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 810.5 | 270.3 | 4718.6 | 7471.1 | 15929.6 |
| begin | 50000 | 0.5 | 0.3 | 1.2 | 3.6 | 23.6 |
| `get` that finds a value | 573967 | 15.0 | 1.5 | 770.0 | 1114.1 | 3725.4 |
| `get` that finds none | 82025 | 85.9 | 20.0 | 1081.3 | 1572.9 | 3493.2 |
| scan of a prefix | 127988 | 162.5 | 39.9 | 1179.6 | 2031.6 | 6115.3 |
| buffer the writes of a record | 400000 | 3.4 | 1.8 | 15.1 | 26.6 | 46.0 |
| commit | 50000 | 54.0 | 51.2 | 112.6 | 163.8 | 1316.9 |

Slowest transactions, in milliseconds, and the second they ended at: 15.9 at 0.0, 10.9 at 33.1, 10.7 at 17.9, 10.6 at 18.6, 10.5 at 17.3, 10.2 at 17.8, 10.1 at 17.8, 10.1 at 1.7, 9.9 at 18.8, 9.9 at 31.0.

| | fill | steady |
|---|---|---|
| seconds | 61.1 | 40.9 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10111 MiB | 2049 MiB |
| written, as Linux sent to the disk | 10114 MiB | 2049 MiB |
| read from the disk | 1591 MiB | 1868 MiB |
| CPU seconds, all threads | 112.5 | 31.9 |
| slowest transaction, milliseconds | 32.7 | 15.9 |

| steady | |
|---|---|
| records a second, elapsed | 9780 |
| records a second, in the engine | 9870 |
| bytes in a record | 912 |
| seconds to settle afterwards | 10.2 |
| CPU seconds to settle | 6.0 |
| written for each byte received, settled | 7.87 |
| files at the end | 784 MiB |
| memory at most | 274 MiB |
| calls of merge operators | 2800098 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 119.4 s |
| of that, counted by Linux as waiting for a disk | 30.5 s |
| CPU time, all threads | 153.3 s |
| `nvme1n1`: read, written | 4418, 12891 MiB |
| speed, both ways | 152 MB/s |
| requests | 1002 a second, 148 KiB each |
| busy | 58% of the time |
| queue depth while busy | 3.2 |
