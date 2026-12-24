xf /mnt/ebs/xf-pauses-e/store retained=200000 helper=1 batch=32 timeline=results/ebs-long-format.csv records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 2857.0 | 2162.7 | 8650.8 | 27263.0 | 988905.6 |
| begin | 187500 | 1.8 | 1.2 | 2.0 | 319.5 | 3710.9 |
| `get` that finds a value | 8627690 | 11.1 | 1.4 | 47.1 | 983.0 | 6461.6 |
| `get` that finds none | 1212318 | 6.0 | 2.2 | 24.1 | 901.1 | 2996.5 |
| scan of a prefix | 1920032 | 151.2 | 18.9 | 1769.5 | 2687.0 | 9017.8 |
| buffer the writes of a record | 6000000 | 1.7 | 0.8 | 8.4 | 19.5 | 348.1 |
| commit | 187500 | 703.2 | 294.9 | 737.3 | 23593.0 | 988650.1 |
| in it, `apply` of a record | 5999823 | 21.0 | 6.0 | 38.9 | 188.4 | 988410.8 |
| in it, `apply` that ends a cycle | 177 | 485.6 | 213.0 | 1343.5 | 3321.2 | 3321.2 |
| in it, `publish` | 177 | 17227.3 | 17825.8 | 18874.4 | 18887.7 | 18887.7 |

Slowest transactions, in milliseconds, and the second they ended at: 988.9 at 51.2, 977.0 at 510.9, 969.9 at 175.2, 959.6 at 211.2, 944.8 at 414.9, 828.1 at 304.5, 815.7 at 82.5, 780.2 at 112.6, 779.4 at 164.2, 779.0 at 376.7.

| | fill | steady |
|---|---|---|
| seconds | 159.1 | 539.9 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13773 MiB | 22896 MiB |
| written, as Linux sent to the disk | 13799 MiB | 22940 MiB |
| read from the disk | 322 MiB | 12298 MiB |
| CPU seconds, all threads | 136.1 | 358.4 |
| slowest transaction, milliseconds | 1787.8 | 988.9 |

| steady | |
|---|---|
| records a second, elapsed | 11114 |
| records a second, in the engine | 11200 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.40 |
| files at the end | 287, 1133 MiB |
| memory at most | 297 MiB |
| calls of merge operators | 6920564 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 706.7 s |
| of that, counted by Linux as waiting for a disk | 201.7 s |
| CPU time, all threads | 499.2 s |
| `nvme1n1`: read, written | 13056, 37499 MiB |
| speed, both ways | 75 MB/s |
| requests | 1104 a second, 66 KiB each |
| busy | 59% of the time |
| queue depth while busy | 2.3 |
