RocksDB, all phases: [("flushed bytes", 25993628748), ("compaction read bytes", 235710169099), ("compaction written bytes", 249013620609), ("write stall microseconds", 0), ("block cache hits", 100299099), ("block cache misses", 15208098)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-1000-stagger-rocksdb.csv stagger=140000 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4799734 | 54.9 | 22.5 | 385.0 | 1081.3 | 5770.1 |
| begin | 4799734 | 0.5 | 0.4 | 2.4 | 5.4 | 1312.7 |
| `get` that finds a value | 6887694 | 6.8 | 2.9 | 47.1 | 69.6 | 1311.0 |
| `get` that finds none | 984441 | 22.0 | 26.1 | 62.5 | 96.3 | 1127.2 |
| scan of a prefix | 1536140 | 43.4 | 37.9 | 120.8 | 155.6 | 831.5 |
| buffer the writes of a record | 4800000 | 3.2 | 1.9 | 11.5 | 19.5 | 461.9 |
| commit | 4799734 | 23.1 | 13.6 | 112.6 | 1032.2 | 5708.6 |
| record, from arrival to commit | 4800000 | 113.3 | 81.9 | 450.6 | 1245.2 | 5829.7 |

Slowest transactions, in milliseconds, and the second they ended at: 3.2 at 1.8, 2.6 at 182.9, 2.1 at 74.3, 2.0 at 179.7, 1.9 at 112.3, 1.9 at 127.8, 1.9 at 47.9, 1.8 at 92.1, 1.8 at 23.6, 1.8 at 21.5.

| | fill | steady |
|---|---|---|
| seconds | 706.4 | 200.0 |
| received, keys and values | 96758 MiB | 4175 MiB |
| written, as the program asked | 235723 MiB | 25289 MiB |
| written, as Linux sent to the disk | 235801 MiB | 25295 MiB |
| read from the disk | 0 MiB | 0 MiB |
| CPU seconds, all threads | 4112.3 | 477.6 |
| slowest transaction, milliseconds | 47.3 | 5.8 |

| steady | |
|---|---|
| records a second, elapsed | 24000 |
| records a second, in the engine | 437179 |
| bytes in a record | 912 |
| seconds to settle afterwards | 9.4 |
| CPU seconds to settle | 9.4 |
| written for each byte received, settled | 6.37 |
| files at the end | 371, 19476 MiB |
| memory at most | 2983 MiB |
| calls of merge operators | 64917972 |
| read | 11880114 found, 984441 missing, digest 7df71ea1fb9a5087 |
| contents | 195642030 pairs, digest 13a44c39b4d394c2 |

| | |
|---|---|
| memory limit, and most used | 24G, 24477 MiB |
| time | 976.4 s |
| of that, counted by Linux as waiting for a disk | 1.1 s |
| CPU time, all threads | 4659.8 s |
| `nvme2n1`: read, written | 0, 263507 MiB |
| speed, both ways | 283 MB/s |
| requests | 2248 a second, 123 KiB each |
| busy | 6% of the time |
| queue depth while busy | 10.9 |
