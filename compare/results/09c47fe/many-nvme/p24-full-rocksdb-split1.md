RocksDB, all phases: [("flushed bytes", 36504555379), ("compaction read bytes", 257190687446), ("compaction written bytes", 253145013393), ("write stall microseconds", 2206624834), ("block cache hits", 221647133), ("block cache misses", 34966096)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=final/nvme/p24-full-rocksdb-split1.csv split=1 stagger=140000 batch=2 records=2000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 24000000 | 233.7 | 35.8 | 401.4 | 4980.7 | 12845.1 | 23593.0 | 66555.5 |
| begin | 24000000 | 0.5 | 0.2 | 0.5 | 0.8 | 1.7 | 18.9 | 14027.9 |
| `get` that finds a value | 68946090 | 18.6 | 2.2 | 33.8 | 62.5 | 3866.6 | 12582.9 | 58289.3 |
| `get` that finds none | 9774044 | 79.8 | 28.7 | 54.3 | 1441.8 | 10223.6 | 20971.5 | 60083.2 |
| scan of a prefix | 15360128 | 148.4 | 47.1 | 120.8 | 3211.3 | 10485.8 | 20447.2 | 51068.1 |
| buffer the writes of a record | 48000000 | 7.5 | 2.4 | 8.7 | 17.4 | 311.3 | 6160.4 | 19279.7 |
| commit | 24000000 | 37.3 | 17.9 | 38.9 | 65.5 | 5242.9 | 9175.0 | 37914.6 |
| transaction of 128, while filling | 875213 | 6216.5 | 2162.7 | 8650.8 | 21495.8 | 1207959.6 | 1610612.7 | 1915409.1 |

Slowest transactions, in milliseconds, and the second they ended at: 52.4 at 152.4, 49.0 at 114.2, 37.6 at 145.9, 34.1 at 14.3, 34.0 at 9.8, 33.9 at 11.8, 33.1 at 14.0, 32.4 at 113.1, 31.6 at 77.6, 30.7 at 26.3.

| | fill | steady |
|---|---|---|
| seconds | 285.2 | 244.5 |
| received, keys and values | 96758 MiB | 41752 MiB |
| written, as the program asked | 154133 MiB | 99119 MiB |
| written, as Linux sent to the disk | 154181 MiB | 99149 MiB |
| read from the disk | 2613 MiB | 24455 MiB |
| CPU seconds, all threads | 3363.7 | 3776.7 |
| slowest transaction, milliseconds | 1915.4 | 66.6 |

| steady | |
|---|---|
| records a second, elapsed | 196307 |
| records a second, in the engine | 205423 |
| bytes in a record | 912 |
| seconds to settle afterwards | 47.7 |
| CPU seconds to settle | 250.5 |
| written for each byte received, settled | 2.93 |
| files at the end | 593, 20112 MiB |
| memory at most | 3201 MiB |
| calls of merge operators | 95864263 |
| read | 118866422 found, 9774044 missing, digest ee06efe220224f06 |
| contents | 196091218 pairs, digest 49e93a66b4887256 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 642.8 s |
| of that, counted by Linux as waiting for a disk | 9.5 s |
| CPU time, all threads | 7452.7 s |
| `nvme2n1`: read, written | 35558, 278001 MiB |
| speed, both ways | 511 MB/s |
| requests | 4653 a second, 107 KiB each |
| busy | 18% of the time |
| queue depth while busy | 5.3 |
