RocksDB, all phases: [("flushed bytes", 25993616832), ("compaction read bytes", 237831822880), ("compaction written bytes", 250728228164), ("write stall microseconds", 0), ("block cache hits", 100946036), ("block cache misses", 15262019)]
rocksdb /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=final/ebs/p24-1000-rocksdb.csv stagger=140000 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4799754 | 65.5 | 29.7 | 151.6 | 376.8 | 1179.6 | 1769.5 | 4693.8 |
| begin | 4799754 | 0.6 | 0.5 | 0.7 | 2.6 | 5.8 | 10.8 | 1101.0 |
| `get` that finds a value | 6887694 | 6.8 | 2.9 | 28.2 | 48.1 | 69.6 | 163.8 | 1593.8 |
| `get` that finds none | 984441 | 22.2 | 25.6 | 43.0 | 63.5 | 98.3 | 417.8 | 1137.1 |
| scan of a prefix | 1536140 | 46.4 | 37.9 | 92.2 | 129.0 | 802.8 | 1310.7 | 2256.7 |
| buffer the writes of a record | 4800000 | 3.3 | 2.2 | 6.8 | 11.3 | 19.5 | 26.1 | 284.8 |
| commit | 4799754 | 32.5 | 18.4 | 77.8 | 163.8 | 1081.3 | 1703.9 | 4690.9 |
| record, from arrival to commit | 4800000 | 123.8 | 88.1 | 213.0 | 450.6 | 1278.0 | 1900.5 | 7338.0 |
| transaction of 128, while filling | 875213 | 18456.1 | 18350.1 | 22544.4 | 28311.6 | 34603.0 | 39845.9 | 48470.8 |

Slowest transactions, in milliseconds, and the second they ended at: 3.2 at 130.0, 2.2 at 130.0, 2.1 at 185.7, 2.0 at 188.9, 2.0 at 44.6, 2.0 at 150.2, 2.0 at 103.9, 1.9 at 71.7, 1.8 at 185.5, 1.8 at 9.3.

| | fill | steady |
|---|---|---|
| seconds | 692.4 | 200.0 |
| received, keys and values | 96758 MiB | 4175 MiB |
| written, as the program asked | 237339 MiB | 24361 MiB |
| written, as Linux sent to the disk | 237416 MiB | 24366 MiB |
| read from the disk | 1115 MiB | 352 MiB |
| CPU seconds, all threads | 4031.8 | 503.3 |
| slowest transaction, milliseconds | 48.5 | 4.7 |

| steady | |
|---|---|
| records a second, elapsed | 24000 |
| records a second, in the engine | 366259 |
| bytes in a record | 912 |
| seconds to settle afterwards | 17.5 |
| CPU seconds to settle | 17.2 |
| written for each byte received, settled | 6.38 |
| files at the end | 366, 19404 MiB |
| memory at most | 2985 MiB |
| calls of merge operators | 64917985 |
| read | 11880114 found, 984441 missing, digest 7df71ea1fb9a5087 |
| contents | 195642030 pairs, digest 13a44c39b4d394c2 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 970.3 s |
| of that, counted by Linux as waiting for a disk | 17.3 s |
| CPU time, all threads | 4612.6 s |
| `nvme1n1`: read, written | 1469, 265186 MiB |
| speed, both ways | 288 MB/s |
| requests | 1206 a second, 233 KiB each |
| busy | 38% of the time |
| queue depth while busy | 9.4 |
