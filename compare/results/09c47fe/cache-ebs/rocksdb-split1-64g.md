RocksDB, all phases: [("flushed bytes", 30534986343), ("compaction read bytes", 217322263299), ("compaction written bytes", 216972069853), ("write stall microseconds", 4818300597), ("block cache hits", 153790295), ("block cache misses", 22177052)]
rocksdb /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=cache/rocksdb-split1-64g.csv split=1 stagger=140000 batch=2 records=1000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 12000000 | 236.5 | 35.8 | 393.2 | 6160.4 | 15728.6 | 29360.1 | 71291.1 |
| begin | 12000000 | 0.5 | 0.2 | 0.5 | 0.8 | 1.7 | 18.9 | 13049.4 |
| `get` that finds a value | 34455675 | 20.2 | 2.2 | 32.3 | 60.4 | 5111.8 | 16252.9 | 66764.7 |
| `get` that finds none | 4904391 | 87.6 | 28.2 | 53.2 | 770.0 | 12845.1 | 26214.4 | 63843.3 |
| scan of a prefix | 7680032 | 137.6 | 46.1 | 118.8 | 3145.7 | 12320.8 | 25690.1 | 64940.7 |
| buffer the writes of a record | 24000000 | 7.8 | 2.4 | 8.7 | 17.4 | 35.8 | 6160.4 | 18039.3 |
| commit | 12000000 | 38.6 | 17.9 | 38.9 | 63.5 | 6160.4 | 9175.0 | 29896.4 |
| transaction of 128, while filling | 875213 | 7527.2 | 1703.9 | 2555.9 | 11534.3 | 1509949.4 | 1644167.2 | 1777943.2 |

Slowest transactions, in milliseconds, and the second they ended at: 55.9 at 118.1, 44.6 at 66.1, 43.9 at 112.5, 43.0 at 81.2, 40.8 at 82.2, 40.7 at 49.2, 40.4 at 44.6, 40.3 at 66.2, 40.3 at 37.1, 39.8 at 81.7.

| | fill | steady |
|---|---|---|
| seconds | 340.6 | 122.3 |
| received, keys and values | 96758 MiB | 20876 MiB |
| written, as the program asked | 163224 MiB | 51983 MiB |
| written, as Linux sent to the disk | 163268 MiB | 51998 MiB |
| read from the disk | 0 MiB | 0 MiB |
| CPU seconds, all threads | 3014.0 | 1880.2 |
| slowest transaction, milliseconds | 1777.9 | 71.3 |

| steady | |
|---|---|
| records a second, elapsed | 196282 |
| records a second, in the engine | 202924 |
| bytes in a record | 912 |
| seconds to settle afterwards | 46.6 |
| CPU seconds to settle | 215.5 |
| written for each byte received, settled | 3.49 |
| files at the end | 586, 19902 MiB |
| memory at most | 3211 MiB |
| calls of merge operators | 78659861 |
| read | 59415751 found, 4904391 missing, digest 06c871a706b1792c |
| contents | 195882681 pairs, digest 964f7e81cbab748e |

| | |
|---|---|
| memory limit, and most used | 64G, 29412 MiB |
| time | 571.6 s |
| of that, counted by Linux as waiting for a disk | 107.7 s |
| CPU time, all threads | 5170.8 s |
| `nvme1n1`: read, written | 0, 237701 MiB |
| speed, both ways | 436 MB/s |
| requests | 1775 a second, 240 KiB each |
| busy | 65% of the time |
| queue depth while busy | 16.9 |
