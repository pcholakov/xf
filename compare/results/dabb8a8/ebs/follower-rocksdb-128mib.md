RocksDB, all phases: [("flushed bytes", 1107973588), ("compaction read bytes", 8992338562), ("compaction written bytes", 9489977488), ("write stall microseconds", 0), ("block cache hits", 4367362), ("block cache misses", 577546)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/follower-rocksdb-128mib.csv statistics=results/ebs/follower-rocksdb-128mib.txt records=400000 memory=128 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 11075.0 | 9437.2 | 37748.7 | 60817.4 | 71477.0 |
| begin | 3125 | 1.7 | 1.5 | 6.5 | 15.9 | 19.6 |
| `get` that finds a value | 573967 | 12.5 | 1.5 | 60.4 | 1081.3 | 3194.6 |
| `get` that finds none | 82025 | 70.3 | 7.9 | 1048.6 | 1409.0 | 3183.0 |
| scan of a prefix | 127988 | 138.3 | 25.1 | 1146.9 | 1998.8 | 4632.5 |
| buffer the writes of a record | 400000 | 4.3 | 2.1 | 20.5 | 30.7 | 111.5 |
| commit | 3125 | 728.8 | 737.3 | 1032.2 | 2162.7 | 2251.2 |

Slowest transactions, in milliseconds, and the second they ended at: 71.5 at 24.9, 64.8 at 25.5, 62.3 at 25.1, 60.6 at 25.9, 60.6 at 25.0, 60.4 at 25.3, 60.1 at 24.7, 56.8 at 25.4, 56.2 at 24.9, 53.9 at 26.4.

| | fill | steady |
|---|---|---|
| seconds | 54.3 | 34.8 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 7730 MiB | 2158 MiB |
| written, as Linux sent to the disk | 7732 MiB | 2158 MiB |
| read from the disk | 1152 MiB | 1744 MiB |
| CPU seconds, all threads | 97.1 | 29.8 |
| slowest transaction, milliseconds | 19.4 | 71.5 |

| steady | |
|---|---|
| records a second, elapsed | 11490 |
| records a second, in the engine | 11558 |
| bytes in a record | 912 |
| seconds to settle afterwards | 3.8 |
| written for each byte received, settled | 6.84 |
| files at the end | 797 MiB |
| memory at most | 325 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 103.3 s |
| of that, counted by Linux as waiting for a disk | 26.0 s |
| CPU time, all threads | 132.3 s |
| `nvme1n1`: read, written | 3816, 10140 MiB |
| speed, both ways | 142 MB/s |
| requests | 979 a second, 141 KiB each |
| busy | 57% of the time |
| queue depth while busy | 3.1 |
