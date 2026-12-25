RocksDB, all phases: [("flushed bytes", 1113821469), ("compaction read bytes", 10886597598), ("compaction written bytes", 11308933372), ("write stall microseconds", 0), ("block cache hits", 4740867), ("block cache misses", 744240)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results-after/nvme/typical-rocksdb.csv statistics=results-after/nvme/typical-rocksdb.txt records=400000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 77.9 | 20.5 | 688.1 | 1278.0 | 3243.7 |
| begin | 200000 | 0.2 | 0.2 | 0.7 | 1.1 | 33.1 |
| `get` that finds a value | 573967 | 5.5 | 1.3 | 49.2 | 335.9 | 729.6 |
| `get` that finds none | 82025 | 21.7 | 17.4 | 192.5 | 409.6 | 688.3 |
| scan of a prefix | 127988 | 56.6 | 27.6 | 376.8 | 540.7 | 2116.6 |
| buffer the writes of a record | 400000 | 2.5 | 1.4 | 10.8 | 19.5 | 49.0 |
| commit | 200000 | 11.8 | 10.2 | 37.9 | 51.2 | 1163.5 |

Slowest transactions, in milliseconds, and the second they ended at: 3.2 at 0.0, 3.0 at 11.6, 2.5 at 11.7, 2.5 at 11.4, 2.4 at 12.2, 2.3 at 11.4, 2.2 at 12.5, 2.2 at 11.4, 2.1 at 11.5, 2.1 at 15.0.

| | fill | steady |
|---|---|---|
| seconds | 53.3 | 15.9 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9900 MiB | 1614 MiB |
| written, as Linux sent to the disk | 9903 MiB | 1614 MiB |
| read from the disk | 1928 MiB | 1499 MiB |
| CPU seconds, all threads | 109.1 | 24.6 |
| slowest transaction, milliseconds | 6.7 | 3.2 |

| steady | |
|---|---|
| records a second, elapsed | 25164 |
| records a second, in the engine | 25670 |
| bytes in a record | 912 |
| seconds to settle afterwards | 3.9 |
| written for each byte received, settled | 5.61 |
| files at the end | 804 MiB |
| memory at most | 270 MiB |
| calls of merge operators | 2800092 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 78.3 s |
| of that, counted by Linux as waiting for a disk | 5.4 s |
| CPU time, all threads | 140.0 s |
| `nvme2n1`: read, written | 4351, 11891 MiB |
| speed, both ways | 218 MB/s |
| requests | 2432 a second, 87 KiB each |
| busy | 19% of the time |
| queue depth while busy | 2.4 |
