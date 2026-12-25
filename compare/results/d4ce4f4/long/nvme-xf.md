xf /mnt/nvme/xf-levels/store retained=200000 batch=2 records=6000000 timeline=results/nvme-1-base.csv

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3000000 | 206.1 | 37.9 | 1540.1 | 11272.2 | 77543.1 |
| begin | 3000000 | 0.9 | 0.8 | 2.6 | 11.3 | 175.1 |
| `get` that finds a value | 8627690 | 11.8 | 1.5 | 245.8 | 491.5 | 1186.5 |
| `get` that finds none | 1212318 | 57.4 | 18.9 | 450.6 | 753.7 | 1307.0 |
| scan of a prefix | 1920032 | 116.7 | 35.8 | 868.4 | 1212.4 | 1994.3 |
| buffer the writes of a record | 6000000 | 1.4 | 0.7 | 6.3 | 14.8 | 697.3 |
| commit | 3000000 | 70.5 | 21.5 | 450.6 | 11272.2 | 77523.8 |
| in it, `apply` of a record | 5999823 | 32.6 | 9.0 | 254.0 | 1474.6 | 30515.6 |
| in it, `apply` that ends a cycle | 177 | 59436.9 | 59768.8 | 63963.1 | 67384.8 | 67384.8 |
| in it, `publish` | 177 | 9675.0 | 9699.3 | 12582.9 | 12596.8 | 12596.8 |

Slowest transactions, in milliseconds, and the second they ended at: 77.5 at 565.4, 74.2 at 243.9, 73.8 at 525.6, 73.7 at 403.2, 73.4 at 419.5, 73.3 at 269.0, 72.8 at 399.2, 72.6 at 610.7, 72.3 at 489.9, 72.3 at 181.8.

| | fill | steady |
|---|---|---|
| seconds | 124.7 | 624.0 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 23587 MiB | 36445 MiB |
| written, as Linux sent to the disk | 23594 MiB | 36456 MiB |
| read from the disk | 2833 MiB | 56727 MiB |
| CPU seconds, all threads | 116.2 | 370.8 |
| slowest transaction, milliseconds | 70.4 | 77.5 |

| steady | |
|---|---|
| records a second, elapsed | 9616 |
| records a second, in the engine | 9704 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 6.99 |
| files at the end | 2591 MiB |
| memory at most | 327 MiB |
| calls of merge operators | 9134232 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 756.4 s |
| of that, counted by Linux as waiting for a disk | 149.8 s |
| CPU time, all threads | 492.8 s |
| `nvme2n1`: read, written | 61441, 60438 MiB |
| speed, both ways | 169 MB/s |
| requests | 3848 a second, 43 KiB each |
| busy | 35% of the time |
| queue depth while busy | 2.4 |
