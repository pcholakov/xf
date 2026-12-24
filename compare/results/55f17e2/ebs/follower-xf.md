xf /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/follower-xf.csv helper=1 records=400000 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 10403.6 | 9175.0 | 30933.0 | 63963.1 | 74861.1 |
| begin | 3125 | 2.7 | 1.6 | 2.8 | 360.4 | 476.7 |
| `get` that finds a value | 573967 | 11.5 | 1.4 | 557.1 | 950.3 | 3381.5 |
| `get` that finds none | 82025 | 3.7 | 2.3 | 21.5 | 573.4 | 2771.1 |
| scan of a prefix | 127988 | 134.8 | 20.0 | 1671.2 | 2424.8 | 4024.7 |
| buffer the writes of a record | 400000 | 1.8 | 0.9 | 9.7 | 20.5 | 42.3 |
| commit | 3125 | 2446.1 | 1179.6 | 19922.9 | 28311.6 | 33472.7 |
| in it, `apply` of a record | 399989 | 18.6 | 6.0 | 48.1 | 2064.4 | 14511.5 |
| in it, `apply` that ends a cycle | 11 | 199.2 | 188.4 | 259.6 | 259.6 | 259.6 |

Slowest transactions, in milliseconds, and the second they ended at: 74.9 at 0.1, 71.7 at 0.6, 70.8 at 0.3, 62.9 at 0.2, 50.5 at 0.7, 43.5 at 0.7, 42.9 at 1.4, 41.5 at 0.4, 41.0 at 1.6, 40.8 at 0.1.

| | fill | steady |
|---|---|---|
| seconds | 163.1 | 32.7 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13414 MiB | 1487 MiB |
| written, as Linux sent to the disk | 13440 MiB | 1490 MiB |
| read from the disk | 415 MiB | 549 MiB |
| CPU seconds, all threads | 145.4 | 22.6 |
| slowest transaction, milliseconds | 32.7 | 74.9 |

| steady | |
|---|---|
| records a second, elapsed | 12224 |
| records a second, in the engine | 12303 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.28 |
| files at the end | 264, 1062 MiB |
| memory at most | 277 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 203.1 s |
| of that, counted by Linux as waiting for a disk | 30.4 s |
| CPU time, all threads | 172.1 s |
| `nvme1n1`: read, written | 1344, 15209 MiB |
| speed, both ways | 85 MB/s |
| requests | 678 a second, 123 KiB each |
| busy | 39% of the time |
| queue depth while busy | 3.2 |
