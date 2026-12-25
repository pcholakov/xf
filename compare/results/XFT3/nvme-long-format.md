xf /mnt/nvme/xf-pauses-e/store retained=200000 helper=1 batch=32 timeline=results/nvme-long-format.csv records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 1482.5 | 1081.3 | 3670.0 | 10223.6 | 679543.6 |
| begin | 187500 | 1.9 | 1.0 | 2.0 | 327.7 | 2647.4 |
| `get` that finds a value | 8627690 | 5.2 | 1.3 | 44.0 | 368.6 | 4204.5 |
| `get` that finds none | 1212318 | 3.2 | 2.0 | 22.5 | 294.9 | 2735.9 |
| scan of a prefix | 1920032 | 55.0 | 15.1 | 507.9 | 901.1 | 4683.3 |
| buffer the writes of a record | 6000000 | 1.5 | 0.8 | 7.3 | 16.9 | 281.1 |
| commit | 187500 | 608.6 | 286.7 | 737.3 | 9437.2 | 679403.2 |
| in it, `apply` of a record | 5999823 | 18.5 | 5.9 | 36.9 | 200.7 | 679097.5 |
| in it, `apply` that ends a cycle | 177 | 264.2 | 217.1 | 671.7 | 777.9 | 777.9 |
| in it, `publish` | 177 | 2803.4 | 2949.1 | 4225.8 | 4225.8 | 4225.8 |

Slowest transactions, in milliseconds, and the second they ended at: 679.5 at 114.2, 613.4 at 268.0, 604.3 at 163.1, 601.1 at 199.7, 601.0 at 29.1, 593.5 at 170.2, 584.0 at 94.5, 577.5 at 20.2, 562.6 at 45.0, 557.3 at 89.0.

| | fill | steady |
|---|---|---|
| seconds | 110.3 | 281.9 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13776 MiB | 22878 MiB |
| written, as Linux sent to the disk | 13802 MiB | 22922 MiB |
| read from the disk | 319 MiB | 12226 MiB |
| CPU seconds, all threads | 136.2 | 338.6 |
| slowest transaction, milliseconds | 1072.4 | 679.5 |

| steady | |
|---|---|
| records a second, elapsed | 21284 |
| records a second, in the engine | 21586 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.39 |
| files at the end | 287, 1133 MiB |
| memory at most | 297 MiB |
| calls of merge operators | 6920564 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 397.0 s |
| of that, counted by Linux as waiting for a disk | 27.4 s |
| CPU time, all threads | 479.4 s |
| `nvme2n1`: read, written | 12981, 37486 MiB |
| speed, both ways | 133 MB/s |
| requests | 2323 a second, 56 KiB each |
| busy | 19% of the time |
| queue depth while busy | 2.3 |
