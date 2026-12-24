RocksDB, all phases: [("flushed bytes", 1113705419), ("compaction read bytes", 10725537903), ("compaction written bytes", 11103021725), ("write stall microseconds", 0), ("block cache hits", 4817757), ("block cache misses", 744803)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/follower-rocksdb.csv statistics=results/ebs/follower-rocksdb.txt records=400000 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 10401.2 | 8650.8 | 36700.2 | 52428.8 | 62666.3 |
| begin | 3125 | 1.7 | 1.5 | 6.9 | 8.4 | 18.4 |
| `get` that finds a value | 573967 | 10.3 | 1.4 | 52.2 | 999.4 | 2079.9 |
| `get` that finds none | 82025 | 54.6 | 20.0 | 950.3 | 1278.0 | 2531.4 |
| scan of a prefix | 127988 | 141.7 | 31.2 | 1114.1 | 1835.0 | 6979.3 |
| buffer the writes of a record | 400000 | 4.2 | 2.1 | 20.0 | 29.7 | 61.4 |
| commit | 3125 | 724.2 | 720.9 | 1048.6 | 1572.9 | 1689.0 |

Slowest transactions, in milliseconds, and the second they ended at: 62.7 at 22.0, 59.7 at 23.0, 52.0 at 23.4, 51.8 at 0.2, 51.5 at 0.1, 50.6 at 22.0, 49.7 at 22.2, 48.6 at 22.3, 48.1 at 23.3, 47.1 at 22.5.

| | fill | steady |
|---|---|---|
| seconds | 58.2 | 32.7 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9589 MiB | 1725 MiB |
| written, as Linux sent to the disk | 9592 MiB | 1726 MiB |
| read from the disk | 1461 MiB | 1426 MiB |
| CPU seconds, all threads | 108.4 | 28.2 |
| slowest transaction, milliseconds | 17.4 | 62.7 |

| steady | |
|---|---|
| records a second, elapsed | 12228 |
| records a second, in the engine | 12306 |
| bytes in a record | 912 |
| seconds to settle afterwards | 5.4 |
| written for each byte received, settled | 5.93 |
| files at the end | 799 MiB |
| memory at most | 275 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 102.9 s |
| of that, counted by Linux as waiting for a disk | 21.1 s |
| CPU time, all threads | 142.8 s |
| `nvme1n1`: read, written | 3553, 11696 MiB |
| speed, both ways | 155 MB/s |
| requests | 985 a second, 154 KiB each |
| busy | 57% of the time |
| queue depth while busy | 3.3 |
