RocksDB, all phases: [("flushed bytes", 27183840508), ("compaction read bytes", 186525630960), ("compaction written bytes", 187925728195), ("write stall microseconds", 4735685996), ("block cache hits", 114177624), ("block cache misses", 14943862)]
rocksdb /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=results/ebs/p24-full-rocksdb-split1.csv split=1 batch=2 records=500000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 6000000 | 218.8 | 35.8 | 4456.4 | 14155.8 | 77410.8 |
| begin | 6000000 | 0.5 | 0.2 | 0.8 | 1.7 | 16966.3 |
| `get` that finds a value | 17221225 | 18.4 | 2.3 | 59.4 | 3735.6 | 74902.6 |
| `get` that finds none | 2458752 | 79.5 | 25.6 | 901.1 | 11010.0 | 58837.9 |
| scan of a prefix | 3840052 | 127.3 | 44.0 | 3080.2 | 11272.2 | 71731.7 |
| buffer the writes of a record | 12000000 | 7.4 | 2.4 | 17.9 | 34.8 | 21779.5 |
| commit | 6000000 | 36.7 | 18.4 | 64.5 | 6160.4 | 47262.6 |

Slowest transactions, in milliseconds, and the second they ended at: 45.5 at 35.5, 42.2 at 40.2, 40.2 at 9.8, 39.8 at 18.4, 39.1 at 10.0, 34.4 at 19.7, 33.4 at 23.4, 33.4 at 25.6, 33.3 at 42.7, 33.2 at 15.8.

| | fill | steady |
|---|---|---|
| seconds | 348.6 | 62.0 |
| received, keys and values | 95359 MiB | 10438 MiB |
| written, as the program asked | 162852 MiB | 23429 MiB |
| written, as Linux sent to the disk | 162895 MiB | 23436 MiB |
| read from the disk | 2530 MiB | 3191 MiB |
| CPU seconds, all threads | 3057.3 | 898.6 |
| slowest transaction, milliseconds | 1729.0 | 77.4 |

| steady | |
|---|---|
| records a second, elapsed | 193680 |
| records a second, in the engine | 219364 |
| bytes in a record | 912 |
| seconds to settle afterwards | 50.9 |
| CPU seconds to settle | 181.7 |
| written for each byte received, settled | 4.06 |
| files at the end | 556, 19442 MiB |
| memory at most | 3282 MiB |
| calls of merge operators | 68917583 |
| read | 29701177 found, 2458752 missing, digest 7278d8d1698e9653 |
| contents | 195720655 pairs, digest 056378f4c15212f1 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 532.7 s |
| of that, counted by Linux as waiting for a disk | 125.3 s |
| CPU time, all threads | 4199.6 s |
| `nvme1n1`: read, written | 12236, 206514 MiB |
| speed, both ways | 431 MB/s |
| requests | 1892 a second, 222 KiB each |
| busy | 68% of the time |
| queue depth while busy | 14.5 |
