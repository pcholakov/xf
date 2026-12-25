RocksDB, all phases: [("flushed bytes", 25993652935), ("compaction read bytes", 234397032603), ("compaction written bytes", 247546615142), ("write stall microseconds", 1279), ("block cache hits", 100741270), ("block cache misses", 15154282)]
rocksdb /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=results/ebs/p24-1000-stagger-rocksdb.csv stagger=140000 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4799431 | 61.2 | 25.1 | 409.6 | 1212.4 | 5927.5 |
| begin | 4799431 | 0.5 | 0.5 | 2.4 | 5.9 | 927.0 |
| `get` that finds a value | 6887694 | 7.0 | 3.2 | 46.1 | 69.6 | 1332.3 |
| `get` that finds none | 984441 | 22.2 | 26.1 | 61.4 | 100.4 | 1466.3 |
| scan of a prefix | 1536140 | 47.3 | 38.9 | 135.2 | 786.4 | 2671.7 |
| buffer the writes of a record | 4800000 | 3.3 | 2.0 | 11.5 | 20.0 | 364.5 |
| commit | 4799431 | 27.7 | 15.4 | 151.6 | 1114.1 | 5924.7 |
| record, from arrival to commit | 4800000 | 120.0 | 84.0 | 483.3 | 1376.3 | 7250.1 |

Slowest transactions, in milliseconds, and the second they ended at: 4.6 at 1.5, 3.5 at 0.1, 3.5 at 6.6, 3.4 at 2.5, 2.9 at 6.6, 2.4 at 0.7, 2.0 at 3.0, 2.0 at 36.0, 1.9 at 136.0, 1.9 at 53.7.

| | fill | steady |
|---|---|---|
| seconds | 752.5 | 200.0 |
| received, keys and values | 96758 MiB | 4175 MiB |
| written, as the program asked | 235668 MiB | 23500 MiB |
| written, as Linux sent to the disk | 235745 MiB | 23506 MiB |
| read from the disk | 17 MiB | 196 MiB |
| CPU seconds, all threads | 4167.6 | 491.2 |
| slowest transaction, milliseconds | 50.7 | 5.9 |

| steady | |
|---|---|
| records a second, elapsed | 23999 |
| records a second, in the engine | 392120 |
| bytes in a record | 912 |
| seconds to settle afterwards | 13.1 |
| CPU seconds to settle | 12.3 |
| written for each byte received, settled | 6.05 |
| files at the end | 374, 19550 MiB |
| memory at most | 2966 MiB |
| calls of merge operators | 64917993 |
| read | 11880114 found, 984441 missing, digest 7df71ea1fb9a5087 |
| contents | 195642030 pairs, digest 13a44c39b4d394c2 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 1027.6 s |
| of that, counted by Linux as waiting for a disk | 13.8 s |
| CPU time, all threads | 4732.3 s |
| `nvme1n1`: read, written | 245, 262173 MiB |
| speed, both ways | 268 MB/s |
| requests | 1112 a second, 235 KiB each |
| busy | 36% of the time |
| queue depth while busy | 9.1 |
