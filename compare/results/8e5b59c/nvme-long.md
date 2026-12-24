xf /mnt/nvme/xf-pauses/store retained=200000 timeline=results/nvme-long-final.csv batch=32 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 2471.0 | 2097.2 | 7340.0 | 10747.9 | 19036.1 |
| begin | 187500 | 1.2 | 1.1 | 2.1 | 12.8 | 146.9 |
| `get` that finds a value | 8627690 | 7.6 | 1.4 | 143.4 | 352.3 | 991.9 |
| `get` that finds none | 1212318 | 34.2 | 16.9 | 303.1 | 524.3 | 1044.6 |
| scan of a prefix | 1920032 | 84.5 | 31.2 | 606.2 | 933.9 | 1617.4 |
| buffer the writes of a record | 6000000 | 1.5 | 0.8 | 6.8 | 14.6 | 256.2 |
| commit | 187500 | 985.0 | 352.3 | 5111.8 | 8388.6 | 16521.1 |
| in it, `apply` of a record | 5999823 | 30.3 | 10.8 | 286.7 | 1933.3 | 4559.7 |
| in it, `apply` that ends a cycle | 177 | 938.5 | 950.3 | 1376.3 | 4436.8 | 4436.8 |
| in it, `publish` | 177 | 2619.7 | 2752.5 | 3801.1 | 4001.0 | 4001.0 |

Slowest transactions, in milliseconds, and the second they ended at: 19.0 at 356.8, 18.8 at 2.1, 18.5 at 239.7, 18.1 at 442.3, 17.3 at 38.3, 17.2 at 456.0, 16.8 at 409.9, 16.8 at 198.7, 16.6 at 121.0, 16.6 at 276.1.

| | fill | steady |
|---|---|---|
| seconds | 111.1 | 467.2 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 23354 MiB | 37685 MiB |
| written, as Linux sent to the disk | 23399 MiB | 37758 MiB |
| read from the disk | 2244 MiB | 45206 MiB |
| CPU seconds, all threads | 96.3 | 294.1 |
| slowest transaction, milliseconds | 26.5 | 19.0 |

| steady | |
|---|---|
| records a second, elapsed | 12843 |
| records a second, in the engine | 12950 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.23 |
| files at the end | 1957 MiB |
| memory at most | 269 MiB |
| calls of merge operators | 6920564 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 583.7 s |
| of that, counted by Linux as waiting for a disk | 100.2 s |
| CPU time, all threads | 394.7 s |
| `nvme2n1`: read, written | 48681, 62103 MiB |
| speed, both ways | 199 MB/s |
| requests | 4072 a second, 48 KiB each |
| busy | 32% of the time |
| queue depth while busy | 2.0 |
