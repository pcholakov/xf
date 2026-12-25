RocksDB, all phases: [("flushed bytes", 2985011200), ("compaction read bytes", 53417757539), ("compaction written bytes", 53967163172), ("write stall microseconds", 0), ("block cache hits", 25179425), ("block cache misses", 5585147)]
rocksdb /mnt/ebs/xf-v4/store partitions=1 retained=200000 timeline=final/ebs/long-rocksdb.csv batch=2 records=8000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4000000 | 218.4 | 26.6 | 1015.8 | 2359.3 | 3866.6 | 5898.2 | 18787.3 |
| begin | 4000000 | 0.3 | 0.2 | 0.6 | 1.1 | 1.3 | 20.5 | 458.3 |
| `get` that finds a value | 11506971 | 15.2 | 1.7 | 26.1 | 688.1 | 1114.1 | 1998.8 | 9781.0 |
| `get` that finds none | 1613036 | 86.0 | 22.5 | 55.3 | 1081.3 | 1835.0 | 3866.6 | 11702.5 |
| scan of a prefix | 2560008 | 182.0 | 55.3 | 852.0 | 1310.7 | 2424.8 | 4325.4 | 18461.4 |
| buffer the writes of a record | 8000000 | 3.3 | 1.8 | 7.2 | 15.1 | 27.6 | 35.8 | 232.0 |
| commit | 4000000 | 16.6 | 13.1 | 35.8 | 56.3 | 73.7 | 368.6 | 1728.8 |
| transaction of 128, while filling | 35944 | 1573.3 | 1507.3 | 1867.8 | 3801.1 | 12320.8 | 17825.8 | 19590.0 |

Slowest transactions, in milliseconds, and the second they ended at: 18.8 at 43.7, 15.2 at 869.1, 13.3 at 541.8, 13.2 at 345.5, 12.3 at 197.8, 12.0 at 206.8, 11.8 at 677.5, 10.8 at 237.7, 10.1 at 22.0, 10.0 at 819.6.

| | fill | steady |
|---|---|---|
| seconds | 70.7 | 883.6 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 10123 MiB | 43498 MiB |
| written, as Linux sent to the disk | 10126 MiB | 43506 MiB |
| read from the disk | 1817 MiB | 41741 MiB |
| CPU seconds, all threads | 131.7 | 770.9 |
| slowest transaction, milliseconds | 19.6 | 18.8 |

| steady | |
|---|---|
| records a second, elapsed | 9054 |
| records a second, in the engine | 9157 |
| bytes in a record | 912 |
| seconds to settle afterwards | 11.8 |
| CPU seconds to settle | 7.0 |
| written for each byte received, settled | 6.35 |
| files at the end | 23, 795 MiB |
| memory at most | 264 MiB |
| calls of merge operators | 8235060 |
| read | 19826997 found, 1613036 missing, digest 8cf16ab7b9052145 |
| contents | 8186514 pairs, digest 07a36107ce42a532 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 972.9 s |
| of that, counted by Linux as waiting for a disk | 392.1 s |
| CPU time, all threads | 912.8 s |
| `nvme1n1`: read, written | 44503, 54454 MiB |
| speed, both ways | 107 MB/s |
| requests | 1183 a second, 88 KiB each |
| busy | 70% of the time |
| queue depth while busy | 2.1 |
