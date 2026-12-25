RocksDB, all phases: [("flushed bytes", 25811931581), ("compaction read bytes", 173404600031), ("compaction written bytes", 175923053023), ("write stall microseconds", 4635410220), ("block cache hits", 98814938), ("block cache misses", 11493050)]
rocksdb /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=results/ebs/p24-1000-stagger-rocksdb-split1.csv split=1 stagger=140000 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4799896 | 44.7 | 15.6 | 360.4 | 933.9 | 10929.8 |
| begin | 4799896 | 0.5 | 0.4 | 1.9 | 5.2 | 1106.3 |
| `get` that finds a value | 6887694 | 6.9 | 3.1 | 47.1 | 69.6 | 7863.1 |
| `get` that finds none | 984441 | 22.0 | 25.6 | 61.4 | 106.5 | 3969.3 |
| scan of a prefix | 1536140 | 47.1 | 37.9 | 135.2 | 802.8 | 4266.6 |
| buffer the writes of a record | 4800000 | 3.1 | 1.8 | 10.8 | 20.0 | 697.1 |
| commit | 4799896 | 11.7 | 7.3 | 39.9 | 52.2 | 2479.0 |
| record, from arrival to commit | 4800000 | 102.9 | 73.7 | 426.0 | 999.4 | 17835.0 |

Slowest transactions, in milliseconds, and the second they ended at: 10.9 at 0.0, 7.6 at 0.0, 4.8 at 0.0, 2.8 at 0.0, 2.7 at 0.0, 2.4 at 0.2, 2.1 at 0.1, 2.0 at 21.4, 1.9 at 0.4, 1.8 at 0.3.

| | fill | steady |
|---|---|---|
| seconds | 355.9 | 200.0 |
| received, keys and values | 96758 MiB | 4175 MiB |
| written, as the program asked | 166800 MiB | 21891 MiB |
| written, as Linux sent to the disk | 166845 MiB | 21896 MiB |
| read from the disk | 3047 MiB | 868 MiB |
| CPU seconds, all threads | 3167.9 | 411.3 |
| slowest transaction, milliseconds | 1733.6 | 10.9 |

| steady | |
|---|---|
| records a second, elapsed | 23999 |
| records a second, in the engine | 536401 |
| bytes in a record | 912 |
| seconds to settle afterwards | 27.4 |
| CPU seconds to settle | 28.0 |
| written for each byte received, settled | 6.14 |
| files at the end | 539, 19272 MiB |
| memory at most | 3272 MiB |
| calls of merge operators | 64917969 |
| read | 11880114 found, 984441 missing, digest 7df71ea1fb9a5087 |
| contents | 195642030 pairs, digest 13a44c39b4d394c2 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 644.9 s |
| of that, counted by Linux as waiting for a disk | 99.5 s |
| CPU time, all threads | 3668.1 s |
| `nvme1n1`: read, written | 3948, 193686 MiB |
| speed, both ways | 321 MB/s |
| requests | 1341 a second, 234 KiB each |
| busy | 52% of the time |
| queue depth while busy | 14.9 |
