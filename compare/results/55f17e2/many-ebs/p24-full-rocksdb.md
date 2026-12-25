RocksDB, all phases: [("flushed bytes", 27380047495), ("compaction read bytes", 261817979567), ("compaction written bytes", 274538744647), ("write stall microseconds", 0), ("block cache hits", 115817231), ("block cache misses", 18681827)]
rocksdb /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=results/ebs/p24-full-rocksdb.csv batch=2 records=500000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 6000000 | 806.7 | 770.0 | 2064.4 | 3735.6 | 10927.4 |
| begin | 6000000 | 1.4 | 1.2 | 2.9 | 18.4 | 1897.6 |
| `get` that finds a value | 17221225 | 10.4 | 3.6 | 67.6 | 720.9 | 9137.4 |
| `get` that finds none | 2458752 | 38.9 | 28.2 | 135.2 | 1114.1 | 9991.2 |
| scan of a prefix | 3840052 | 63.0 | 52.2 | 720.9 | 1212.4 | 7814.0 |
| buffer the writes of a record | 12000000 | 5.1 | 3.7 | 18.4 | 29.7 | 2183.4 |
| commit | 6000000 | 709.0 | 688.1 | 1671.2 | 3473.4 | 10311.4 |

Slowest transactions, in milliseconds, and the second they ended at: 10.1 at 58.0, 7.7 at 127.5, 7.1 at 121.7, 6.9 at 121.4, 6.8 at 113.9, 6.6 at 128.9, 6.4 at 50.4, 6.2 at 14.9, 6.2 at 50.6, 6.1 at 48.6.

| | fill | steady |
|---|---|---|
| seconds | 667.2 | 204.8 |
| received, keys and values | 95359 MiB | 10438 MiB |
| written, as the program asked | 229562 MiB | 49858 MiB |
| written, as Linux sent to the disk | 229637 MiB | 49869 MiB |
| read from the disk | 0 MiB | 7428 MiB |
| CPU seconds, all threads | 3900.1 | 1323.2 |
| slowest transaction, milliseconds | 49.9 | 10.9 |

| steady | |
|---|---|
| records a second, elapsed | 58591 |
| records a second, in the engine | 59500 |
| bytes in a record | 912 |
| seconds to settle afterwards | 58.7 |
| CPU seconds to settle | 70.4 |
| written for each byte received, settled | 5.60 |
| files at the end | 376, 19319 MiB |
| memory at most | 2998 MiB |
| calls of merge operators | 68917486 |
| read | 29701177 found, 2458752 missing, digest 7278d8d1698e9653 |
| contents | 195720655 pairs, digest 056378f4c15212f1 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 1013.1 s |
| of that, counted by Linux as waiting for a disk | 56.9 s |
| CPU time, all threads | 5355.3 s |
| `nvme1n1`: read, written | 12555, 289293 MiB |
| speed, both ways | 312 MB/s |
| requests | 1404 a second, 217 KiB each |
| busy | 45% of the time |
| queue depth while busy | 8.6 |
