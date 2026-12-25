RocksDB, all phases: [("flushed bytes", 19055335535), ("compaction read bytes", 384052577788), ("compaction written bytes", 386288789147), ("write stall microseconds", 0), ("block cache hits", 55096372), ("block cache misses", 15041034)]
rocksdb /mnt/ebs/xf-v4/store retained=2000000 timeline=results/ebs/large-hard-rocksdb.csv batch=2 random=100 records=4000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 2000000 | 1024.9 | 32.8 | 7602.2 | 11272.2 | 22562.8 |
| begin | 2000000 | 0.4 | 0.2 | 1.3 | 1.9 | 334.6 |
| `get` that finds a value | 5760005 | 127.1 | 2.1 | 1310.7 | 2424.8 | 16332.7 |
| `get` that finds none | 799989 | 542.7 | 720.9 | 1998.8 | 3801.1 | 9291.7 |
| scan of a prefix | 1279968 | 643.0 | 868.4 | 2162.7 | 3997.7 | 11704.0 |
| buffer the writes of a record | 4000000 | 3.9 | 1.9 | 15.6 | 29.2 | 120.3 |
| commit | 2000000 | 22.1 | 16.4 | 69.6 | 90.1 | 1922.3 |

Slowest transactions, in milliseconds, and the second they ended at: 22.6 at 426.8, 19.9 at 1635.1, 18.7 at 363.9, 18.4 at 1295.0, 17.6 at 12.5, 17.6 at 22.0, 17.5 at 1942.8, 17.1 at 1856.5, 17.0 at 1174.3, 17.0 at 1515.4.

| | fill | steady |
|---|---|---|
| seconds | 4074.8 | 2056.3 |
| received, keys and values | 39727 MiB | 3479 MiB |
| written, as the program asked | 319502 MiB | 66303 MiB |
| written, as Linux sent to the disk | 319559 MiB | 66312 MiB |
| read from the disk | 444497 MiB | 166961 MiB |
| CPU seconds, all threads | 2967.5 | 743.9 |
| slowest transaction, milliseconds | 85.6 | 22.6 |

| steady | |
|---|---|
| records a second, elapsed | 1945 |
| records a second, in the engine | 1951 |
| bytes in a record | 912 |
| seconds to settle afterwards | 11.1 |
| CPU seconds to settle | 3.7 |
| written for each byte received, settled | 19.29 |
| files at the end | 259, 14473 MiB |
| memory at most | 292 MiB |
| calls of merge operators | 28780490 |
| read | 9919887 found, 799989 missing, digest 768e09e368a3feac |
| contents | 78401727 pairs, digest 573aec98f5e74f45 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 6322.3 s |
| of that, counted by Linux as waiting for a disk | 3087.4 s |
| CPU time, all threads | 3755.1 s |
| `nvme1n1`: read, written | 626583, 387505 MiB |
| speed, both ways | 168 MB/s |
| requests | 1507 a second, 109 KiB each |
| busy | 88% of the time |
| queue depth while busy | 2.2 |
