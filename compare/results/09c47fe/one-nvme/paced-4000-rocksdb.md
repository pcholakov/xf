RocksDB, all phases: [("flushed bytes", 1310835080), ("compaction read bytes", 16183351526), ("compaction written bytes", 16624200481), ("write stall microseconds", 0), ("block cache hits", 6314084), ("block cache misses", 1270822)]
rocksdb /mnt/nvme/xf-v4/store partitions=1 retained=200000 timeline=final/nvme/paced-4000-rocksdb.csv batch=32 rate=4000 records=1200000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 1116240 | 62.3 | 12.3 | 108.5 | 786.4 | 1212.4 | 1802.2 | 4007.9 |
| begin | 1116240 | 0.4 | 0.4 | 0.5 | 1.0 | 4.0 | 6.0 | 1157.3 |
| `get` that finds a value | 1722868 | 7.8 | 2.2 | 26.6 | 56.3 | 417.8 | 507.9 | 1643.8 |
| `get` that finds none | 245142 | 33.4 | 24.1 | 42.0 | 393.2 | 499.7 | 622.6 | 1085.4 |
| scan of a prefix | 384044 | 85.1 | 39.9 | 217.1 | 466.9 | 737.3 | 917.5 | 1846.8 |
| buffer the writes of a record | 1200000 | 3.2 | 1.7 | 6.4 | 14.3 | 23.6 | 34.8 | 41.0 |
| commit | 1116240 | 9.8 | 5.4 | 20.5 | 44.0 | 71.7 | 303.1 | 1456.7 |
| record, from arrival to commit | 1200000 | 164.5 | 71.7 | 434.2 | 1212.4 | 2162.7 | 3538.9 | 6317.8 |
| transaction of 128, while filling | 35944 | 1553.4 | 1507.3 | 1933.3 | 3145.7 | 5505.0 | 6815.7 | 7430.0 |

Slowest transactions, in milliseconds, and the second they ended at: 4.0 at 0.5, 3.5 at 57.5, 3.1 at 177.0, 3.0 at 136.2, 2.9 at 53.1, 2.8 at 0.0, 2.7 at 0.0, 2.6 at 102.6, 2.5 at 95.8, 2.5 at 54.1.

| | fill | steady |
|---|---|---|
| seconds | 69.8 | 300.0 |
| received, keys and values | 3973 MiB | 1044 MiB |
| written, as the program asked | 10493 MiB | 5806 MiB |
| written, as Linux sent to the disk | 10496 MiB | 5807 MiB |
| read from the disk | 2352 MiB | 4827 MiB |
| CPU seconds, all threads | 138.6 | 112.6 |
| slowest transaction, milliseconds | 7.4 | 4.0 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 17263 |
| bytes in a record | 912 |
| seconds to settle afterwards | 8.9 |
| CPU seconds to settle | 7.6 |
| written for each byte received, settled | 6.34 |
| files at the end | 21, 784 MiB |
| memory at most | 264 MiB |
| calls of merge operators | 3372313 |
| read | 2971004 found, 245142 missing, digest 293e6eda092b55bc |
| contents | 8162587 pairs, digest 95e64c1f460619df |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 383.8 s |
| of that, counted by Linux as waiting for a disk | 20.6 s |
| CPU time, all threads | 262.0 s |
| `nvme2n1`: read, written | 8017, 17162 MiB |
| speed, both ways | 69 MB/s |
| requests | 834 a second, 81 KiB each |
| busy | 12% of the time |
| queue depth while busy | 1.5 |
