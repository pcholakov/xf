RocksDB, all phases: [("flushed bytes", 25993498903), ("compaction read bytes", 232877097699), ("compaction written bytes", 246156139772), ("write stall microseconds", 0), ("block cache hits", 100837465), ("block cache misses", 15145506)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=final/nvme/p24-1000-rocksdb.csv stagger=140000 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4799014 | 60.9 | 27.1 | 139.3 | 393.2 | 1212.4 | 1900.5 | 5786.2 |
| begin | 4799014 | 0.6 | 0.5 | 0.8 | 2.6 | 5.8 | 9.7 | 1191.8 |
| `get` that finds a value | 6887694 | 6.9 | 3.0 | 28.2 | 47.1 | 69.6 | 172.0 | 1837.4 |
| `get` that finds none | 984441 | 22.2 | 26.1 | 42.0 | 63.5 | 100.4 | 426.0 | 3157.5 |
| scan of a prefix | 1536140 | 43.7 | 38.9 | 90.1 | 127.0 | 200.7 | 450.6 | 1282.8 |
| buffer the writes of a record | 4800000 | 3.3 | 2.0 | 6.5 | 11.5 | 18.9 | 27.1 | 1098.4 |
| commit | 4799014 | 28.6 | 16.9 | 61.4 | 147.5 | 1146.9 | 1835.0 | 5778.0 |
| record, from arrival to commit | 4800000 | 120.4 | 86.0 | 200.7 | 466.9 | 1409.0 | 2949.1 | 7821.7 |
| transaction of 128, while filling | 875213 | 19090.7 | 18874.4 | 23593.0 | 30408.7 | 36700.2 | 41943.0 | 49921.0 |

Slowest transactions, in milliseconds, and the second they ended at: 5.0 at 1.0, 3.8 at 170.6, 3.7 at 1.0, 3.5 at 1.5, 3.4 at 1.4, 2.9 at 1.5, 2.8 at 1.2, 2.6 at 1.2, 2.5 at 0.3, 2.5 at 1.5.

| | fill | steady |
|---|---|---|
| seconds | 707.4 | 200.0 |
| received, keys and values | 96758 MiB | 4175 MiB |
| written, as the program asked | 233962 MiB | 23130 MiB |
| written, as Linux sent to the disk | 234039 MiB | 23135 MiB |
| read from the disk | 795 MiB | 210 MiB |
| CPU seconds, all threads | 4103.1 | 488.5 |
| slowest transaction, milliseconds | 49.9 | 5.8 |

| steady | |
|---|---|
| records a second, elapsed | 24000 |
| records a second, in the engine | 393868 |
| bytes in a record | 912 |
| seconds to settle afterwards | 16.8 |
| CPU seconds to settle | 16.6 |
| written for each byte received, settled | 6.14 |
| files at the end | 363, 19507 MiB |
| memory at most | 2989 MiB |
| calls of merge operators | 64917979 |
| read | 11880114 found, 984441 missing, digest 7df71ea1fb9a5087 |
| contents | 195642030 pairs, digest 13a44c39b4d394c2 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 983.8 s |
| of that, counted by Linux as waiting for a disk | 1.5 s |
| CPU time, all threads | 4667.8 s |
| `nvme2n1`: read, written | 1036, 260759 MiB |
| speed, both ways | 279 MB/s |
| requests | 2230 a second, 122 KiB each |
| busy | 6% of the time |
| queue depth while busy | 10.5 |
