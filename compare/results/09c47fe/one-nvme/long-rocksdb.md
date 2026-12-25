RocksDB, all phases: [("flushed bytes", 2984905441), ("compaction read bytes", 49542764105), ("compaction written bytes", 49910915987), ("write stall microseconds", 0), ("block cache hits", 25481317), ("block cache misses", 5511079)]
rocksdb /mnt/nvme/xf-v4/store partitions=1 retained=200000 timeline=final/nvme/long-rocksdb.csv batch=2 records=8000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4000000 | 108.0 | 25.6 | 393.2 | 901.1 | 1409.0 | 1933.3 | 3125.9 |
| begin | 4000000 | 0.3 | 0.2 | 0.4 | 0.9 | 1.2 | 17.4 | 237.1 |
| `get` that finds a value | 11506971 | 7.3 | 1.6 | 25.1 | 73.7 | 409.6 | 540.7 | 1432.3 |
| `get` that finds none | 1613036 | 32.8 | 22.5 | 47.1 | 385.0 | 516.1 | 688.1 | 1360.3 |
| scan of a prefix | 2560008 | 81.5 | 62.5 | 184.3 | 466.9 | 720.9 | 950.3 | 1590.6 |
| buffer the writes of a record | 8000000 | 3.2 | 1.7 | 6.5 | 14.3 | 24.6 | 33.8 | 497.0 |
| commit | 4000000 | 15.0 | 12.8 | 28.7 | 49.2 | 65.5 | 335.9 | 1515.2 |
| transaction of 128, while filling | 35944 | 1543.4 | 1507.3 | 1867.8 | 3145.7 | 6422.5 | 8912.9 | 12293.9 |

Slowest transactions, in milliseconds, and the second they ended at: 3.1 at 63.2, 2.9 at 394.9, 2.8 at 13.7, 2.8 at 13.5, 2.8 at 33.1, 2.8 at 0.0, 2.7 at 13.7, 2.7 at 13.3, 2.7 at 14.1, 2.7 at 13.9.

| | fill | steady |
|---|---|---|
| seconds | 65.6 | 440.3 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 10086 MiB | 40025 MiB |
| written, as Linux sent to the disk | 10089 MiB | 40033 MiB |
| read from the disk | 2097 MiB | 43836 MiB |
| CPU seconds, all threads | 134.9 | 713.7 |
| slowest transaction, milliseconds | 12.3 | 3.1 |

| steady | |
|---|---|
| records a second, elapsed | 18170 |
| records a second, in the engine | 18524 |
| bytes in a record | 912 |
| seconds to settle afterwards | 4.7 |
| CPU seconds to settle | 4.0 |
| written for each byte received, settled | 5.80 |
| files at the end | 21, 819 MiB |
| memory at most | 282 MiB |
| calls of merge operators | 8235387 |
| read | 19826997 found, 1613036 missing, digest 8cf16ab7b9052145 |
| contents | 8186514 pairs, digest 07a36107ce42a532 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 517.8 s |
| of that, counted by Linux as waiting for a disk | 72.0 s |
| CPU time, all threads | 856.3 s |
| `nvme2n1`: read, written | 46942, 50575 MiB |
| speed, both ways | 197 MB/s |
| requests | 3043 a second, 63 KiB each |
| busy | 41% of the time |
| queue depth while busy | 1.5 |
