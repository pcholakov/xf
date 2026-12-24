RocksDB, all phases: [("flushed bytes", 1113812706), ("compaction read bytes", 11314372528), ("compaction written bytes", 11665831544), ("write stall microseconds", 0), ("block cache hits", 4749155), ("block cache misses", 763673)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-long/ebs-repeat-1/typical-rocksdb.csv statistics=results-long/ebs-repeat-1/typical-rocksdb.txt records=400000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 127.4 | 22.0 | 1933.3 | 4718.6 | 11342.9 |
| begin | 200000 | 0.2 | 0.2 | 0.9 | 1.2 | 45.5 |
| `get` that finds a value | 573967 | 10.8 | 1.3 | 48.1 | 1114.1 | 2696.2 |
| `get` that finds none | 82025 | 40.4 | 18.4 | 999.4 | 1245.2 | 3350.6 |
| scan of a prefix | 127988 | 95.8 | 27.1 | 1114.1 | 1802.2 | 4243.2 |
| buffer the writes of a record | 400000 | 2.8 | 1.5 | 12.5 | 22.5 | 113.1 |
| commit | 200000 | 12.9 | 11.0 | 44.0 | 59.4 | 1179.4 |

Slowest transactions, in milliseconds, and the second they ended at: 11.3 at 22.7, 11.3 at 22.3, 11.1 at 22.2, 10.7 at 22.6, 10.6 at 23.0, 10.6 at 22.1, 10.5 at 22.5, 10.2 at 23.0, 9.5 at 22.3, 8.8 at 24.5.

| | fill | steady |
|---|---|---|
| seconds | 66.9 | 25.8 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10247 MiB | 1358 MiB |
| written, as Linux sent to the disk | 10251 MiB | 1359 MiB |
| read from the disk | 2121 MiB | 976 MiB |
| CPU seconds, all threads | 115.4 | 24.6 |
| slowest transaction, milliseconds | 27.8 | 11.3 |

| steady | |
|---|---|
| records a second, elapsed | 15483 |
| records a second, in the engine | 15696 |
| bytes in a record | 912 |
| seconds to settle afterwards | 10.6 |
| CPU seconds to settle | 5.4 |
| written for each byte received, settled | 5.58 |
| files at the end | 788 MiB |
| memory at most | 264 MiB |
| calls of merge operators | 2800094 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 109.9 s |
| of that, counted by Linux as waiting for a disk | 23.3 s |
| CPU time, all threads | 148.2 s |
| `nvme1n1`: read, written | 4052, 12233 MiB |
| speed, both ways | 155 MB/s |
| requests | 909 a second, 167 KiB each |
| busy | 54% of the time |
| queue depth while busy | 3.4 |
