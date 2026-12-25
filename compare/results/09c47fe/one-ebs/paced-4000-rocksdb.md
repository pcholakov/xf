RocksDB, all phases: [("flushed bytes", 1310751097), ("compaction read bytes", 15890577937), ("compaction written bytes", 16285435982), ("write stall microseconds", 0), ("block cache hits", 6722683), ("block cache misses", 1268518)]
rocksdb /mnt/ebs/xf-v4/store partitions=1 retained=200000 timeline=final/ebs/paced-4000-rocksdb.csv batch=32 rate=4000 records=1200000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 902007 | 131.7 | 14.1 | 180.2 | 2064.4 | 7209.0 | 13631.5 | 23391.4 |
| begin | 902007 | 0.4 | 0.4 | 0.6 | 1.1 | 5.1 | 16.1 | 1036.2 |
| `get` that finds a value | 1722868 | 13.0 | 2.2 | 27.1 | 60.4 | 1114.1 | 1736.7 | 6094.9 |
| `get` that finds none | 245142 | 68.7 | 24.1 | 49.2 | 1081.3 | 1605.6 | 3538.9 | 5439.8 |
| scan of a prefix | 384044 | 164.4 | 44.0 | 770.0 | 1245.2 | 2228.2 | 4325.4 | 6782.5 |
| buffer the writes of a record | 1200000 | 3.7 | 1.9 | 8.2 | 18.4 | 26.6 | 36.9 | 82.3 |
| commit | 902007 | 12.9 | 6.0 | 25.1 | 86.0 | 270.3 | 434.2 | 1661.4 |
| record, from arrival to commit | 1200000 | 1605.5 | 86.0 | 2621.4 | 35651.6 | 63963.1 | 75497.5 | 84025.6 |
| transaction of 128, while filling | 35944 | 1585.8 | 1507.3 | 1900.5 | 3211.3 | 12320.8 | 17825.8 | 20677.2 |

Slowest transactions, in milliseconds, and the second they ended at: 23.4 at 0.5, 20.2 at 220.0, 20.1 at 176.9, 19.8 at 264.8, 19.2 at 98.5, 18.9 at 175.6, 18.3 at 0.1, 18.3 at 263.1, 17.8 at 0.1, 17.7 at 263.7.

| | fill | steady |
|---|---|---|
| seconds | 73.0 | 300.0 |
| received, keys and values | 3973 MiB | 1044 MiB |
| written, as the program asked | 10179 MiB | 6166 MiB |
| written, as Linux sent to the disk | 10183 MiB | 6167 MiB |
| read from the disk | 1823 MiB | 5001 MiB |
| CPU seconds, all threads | 135.9 | 117.5 |
| slowest transaction, milliseconds | 20.7 | 23.4 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 10100 |
| bytes in a record | 912 |
| seconds to settle afterwards | 7.2 |
| CPU seconds to settle | 4.7 |
| written for each byte received, settled | 6.33 |
| files at the end | 22, 788 MiB |
| memory at most | 258 MiB |
| calls of merge operators | 3372293 |
| read | 2971004 found, 245142 missing, digest 293e6eda092b55bc |
| contents | 8162587 pairs, digest 95e64c1f460619df |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 387.4 s |
| of that, counted by Linux as waiting for a disk | 70.5 s |
| CPU time, all threads | 261.4 s |
| `nvme1n1`: read, written | 7528, 16838 MiB |
| speed, both ways | 66 MB/s |
| requests | 519 a second, 124 KiB each |
| busy | 34% of the time |
| queue depth while busy | 2.5 |
