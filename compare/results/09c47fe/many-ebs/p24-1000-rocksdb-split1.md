RocksDB, all phases: [("flushed bytes", 25799379139), ("compaction read bytes", 175040998055), ("compaction written bytes", 177027749195), ("write stall microseconds", 5219161948), ("block cache hits", 99462837), ("block cache misses", 11351149)]
rocksdb /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=final/ebs/p24-1000-rocksdb-split1.csv split=1 stagger=140000 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4799968 | 42.3 | 15.1 | 100.4 | 352.3 | 466.9 | 1114.1 | 8141.3 |
| begin | 4799968 | 0.5 | 0.4 | 0.7 | 2.6 | 5.2 | 8.7 | 971.1 |
| `get` that finds a value | 6887694 | 6.6 | 2.9 | 27.1 | 44.0 | 67.6 | 225.3 | 5678.5 |
| `get` that finds none | 984441 | 21.4 | 25.6 | 41.0 | 60.4 | 102.4 | 802.8 | 4501.1 |
| scan of a prefix | 1536140 | 43.5 | 36.9 | 94.2 | 124.9 | 159.7 | 819.2 | 4525.4 |
| buffer the writes of a record | 4800000 | 3.0 | 1.7 | 5.9 | 10.5 | 18.9 | 27.1 | 553.4 |
| commit | 4799968 | 10.9 | 6.8 | 23.6 | 35.8 | 49.2 | 442.4 | 1567.2 |
| record, from arrival to commit | 4800000 | 99.1 | 73.7 | 159.7 | 409.6 | 540.7 | 1179.6 | 8148.6 |
| transaction of 128, while filling | 875213 | 7767.5 | 1671.2 | 2424.8 | 6160.4 | 1509949.4 | 1644167.2 | 1810252.4 |

Slowest transactions, in milliseconds, and the second they ended at: 5.8 at 0.0, 1.8 at 61.0, 1.7 at 46.3, 1.5 at 46.4, 1.5 at 12.5, 1.4 at 149.9, 1.4 at 38.4, 1.4 at 51.3, 1.4 at 82.3, 1.4 at 47.1.

| | fill | steady |
|---|---|---|
| seconds | 365.5 | 200.0 |
| received, keys and values | 96758 MiB | 4175 MiB |
| written, as the program asked | 170816 MiB | 22335 MiB |
| written, as Linux sent to the disk | 170859 MiB | 22340 MiB |
| read from the disk | 3362 MiB | 747 MiB |
| CPU seconds, all threads | 3095.9 | 411.3 |
| slowest transaction, milliseconds | 1810.3 | 8.1 |

| steady | |
|---|---|
| records a second, elapsed | 24000 |
| records a second, in the engine | 567690 |
| bytes in a record | 912 |
| seconds to settle afterwards | 3.0 |
| CPU seconds to settle | 2.3 |
| written for each byte received, settled | 5.43 |
| files at the end | 543, 19321 MiB |
| memory at most | 3325 MiB |
| calls of merge operators | 64917980 |
| read | 11880114 found, 984441 missing, digest 7df71ea1fb9a5087 |
| contents | 195642030 pairs, digest 13a44c39b4d394c2 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 632.5 s |
| of that, counted by Linux as waiting for a disk | 122.9 s |
| CPU time, all threads | 3571.6 s |
| `nvme1n1`: read, written | 4239, 194726 MiB |
| speed, both ways | 330 MB/s |
| requests | 1364 a second, 236 KiB each |
| busy | 56% of the time |
| queue depth while busy | 16.2 |
