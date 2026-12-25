xf /mnt/nvme/xf-compare/v3/store helper=1 retained=200000 timeline=results/nvme/long32-xf.csv batch=32 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 1447.5 | 1245.2 | 4980.7 | 7471.1 | 10496.2 |
| begin | 187500 | 2.4 | 1.2 | 2.4 | 344.1 | 2650.4 |
| `get` that finds a value | 8627690 | 5.4 | 1.4 | 43.0 | 376.8 | 3698.0 |
| `get` that finds none | 1212318 | 3.3 | 2.0 | 23.0 | 319.5 | 3798.6 |
| scan of a prefix | 1920032 | 58.6 | 16.9 | 540.7 | 917.5 | 4665.7 |
| buffer the writes of a record | 6000000 | 1.6 | 0.8 | 7.6 | 17.4 | 315.8 |
| commit | 187500 | 526.1 | 311.3 | 3866.6 | 6291.5 | 9451.6 |
| in it, `apply` of a record | 5999823 | 16.0 | 6.4 | 54.3 | 1343.5 | 6380.6 |
| in it, `apply` that ends a cycle | 177 | 260.6 | 217.1 | 655.1 | 655.1 | 655.1 |

Slowest transactions, in milliseconds, and the second they ended at: 10.5 at 14.7, 10.4 at 175.5, 10.4 at 259.5, 10.2 at 44.1, 10.0 at 178.5, 10.0 at 160.0, 9.9 at 220.4, 9.9 at 0.1, 9.9 at 136.5, 9.8 at 0.0.

| | fill | steady |
|---|---|---|
| seconds | 108.9 | 275.6 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13414 MiB | 22193 MiB |
| written, as Linux sent to the disk | 13440 MiB | 22236 MiB |
| read from the disk | 418 MiB | 11347 MiB |
| CPU seconds, all threads | 141.1 | 337.6 |
| slowest transaction, milliseconds | 19.8 | 10.5 |

| steady | |
|---|---|
| records a second, elapsed | 21772 |
| records a second, in the engine | 22107 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.26 |
| files at the end | 279, 1106 MiB |
| memory at most | 302 MiB |
| calls of merge operators | 6920696 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 389.3 s |
| of that, counted by Linux as waiting for a disk | 28.8 s |
| CPU time, all threads | 483.3 s |
| `nvme2n1`: read, written | 12233, 36399 MiB |
| speed, both ways | 131 MB/s |
| requests | 2297 a second, 56 KiB each |
| busy | 19% of the time |
| queue depth while busy | 2.3 |
