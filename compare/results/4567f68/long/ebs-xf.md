xf /mnt/ebs/xf-levels/store retained=200000 batch=2 records=6000000 timeline=results/ebs-2-fixed.csv

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3000000 | 548.5 | 38.9 | 4718.6 | 18350.1 | 111473.0 |
| begin | 3000000 | 1.1 | 0.9 | 3.1 | 15.1 | 281.0 |
| `get` that finds a value | 8627690 | 25.3 | 1.6 | 884.7 | 1703.9 | 7175.0 |
| `get` that finds none | 1212318 | 134.6 | 19.5 | 1572.9 | 2097.2 | 8215.4 |
| scan of a prefix | 1920032 | 441.3 | 41.0 | 3080.2 | 3997.7 | 11774.5 |
| buffer the writes of a record | 6000000 | 1.6 | 0.8 | 6.9 | 19.5 | 644.0 |
| commit | 3000000 | 134.6 | 24.1 | 1572.9 | 17825.8 | 108987.4 |
| in it, `apply` of a record | 5999823 | 63.6 | 9.5 | 1146.9 | 2424.8 | 52202.1 |
| in it, `apply` that ends a cycle | 177 | 78874.0 | 79691.8 | 83533.0 | 83533.0 | 83533.0 |
| in it, `publish` | 177 | 22686.3 | 23068.7 | 25779.6 | 25779.6 | 25779.6 |

Slowest transactions, in milliseconds, and the second they ended at: 111.5 at 440.0, 111.0 at 950.0, 110.4 at 571.4, 109.0 at 1006.1, 107.1 at 667.2, 107.1 at 742.7, 106.9 at 220.0, 106.7 at 46.7, 106.4 at 430.3, 106.3 at 1286.2.

| | fill | steady |
|---|---|---|
| seconds | 160.2 | 1652.6 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 23168 MiB | 37191 MiB |
| written, as Linux sent to the disk | 23175 MiB | 37202 MiB |
| read from the disk | 2276 MiB | 50005 MiB |
| CPU seconds, all threads | 116.7 | 431.5 |
| slowest transaction, milliseconds | 121.7 | 111.5 |

| steady | |
|---|---|
| records a second, elapsed | 3631 |
| records a second, in the engine | 3646 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.13 |
| files at the end | 1901 MiB |
| memory at most | 314 MiB |
| calls of merge operators | 9134457 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 1826.4 s |
| of that, counted by Linux as waiting for a disk | 929.8 s |
| CPU time, all threads | 553.4 s |
| `nvme1n1`: read, written | 53484, 60772 MiB |
| speed, both ways | 66 MB/s |
| requests | 1217 a second, 53 KiB each |
| busy | 69% of the time |
| queue depth while busy | 1.8 |
