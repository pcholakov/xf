xf /mnt/ebs/xf-compare/store retained=200000 timeline=results-after/ebs/slow-paced-xf.csv records=400000 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 91293 | 258.0 | 35.8 | 3735.6 | 9699.3 | 102569.9 |
| begin | 91293 | 3.9 | 4.4 | 5.8 | 11.3 | 209.1 |
| `get` that finds a value | 143465 | 28.8 | 5.8 | 884.7 | 1179.6 | 2850.4 |
| `get` that finds none | 20536 | 31.2 | 20.5 | 69.6 | 1081.3 | 1705.5 |
| scan of a prefix | 32020 | 390.8 | 48.1 | 2490.4 | 3538.9 | 7672.1 |
| buffer the writes of a record | 100000 | 2.4 | 1.7 | 7.6 | 12.0 | 473.1 |
| commit | 91293 | 62.2 | 18.9 | 933.9 | 3932.2 | 102556.3 |
| in it, `apply` of a record | 99997 | 52.1 | 15.9 | 901.1 | 1867.8 | 36495.0 |
| in it, `apply` that ends a cycle | 3 | 75832.0 | 77030.8 | 77030.8 | 77030.8 | 77030.8 |
| in it, `publish` | 3 | 24065.4 | 23593.0 | 25521.9 | 25521.9 | 25521.9 |
| record, from arrival to commit | 100000 | 972.0 | 110.6 | 16777.2 | 79691.8 | 106126.0 |

Slowest transactions, in milliseconds, and the second they ended at: 102.6 at 61.8, 99.3 at 95.7, 99.2 at 28.0, 36.6 at 36.3, 33.5 at 70.2, 31.3 at 28.3, 29.7 at 2.5, 28.8 at 99.2, 28.7 at 34.4, 28.3 at 63.5.

| | fill | steady |
|---|---|---|
| seconds | 168.7 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 23587 MiB | 553 MiB |
| written, as Linux sent to the disk | 23594 MiB | 553 MiB |
| read from the disk | 2820 MiB | 525 MiB |
| CPU seconds, all threads | 120.0 | 9.9 |
| slowest transaction, milliseconds | 94.1 | 102.6 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 4245 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.36 |
| files at the end | 1619 MiB |
| memory at most | 273 MiB |
| calls of merge operators | 4644637 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 280.3 s |
| of that, counted by Linux as waiting for a disk | 49.1 s |
| CPU time, all threads | 134.3 s |
| `nvme1n1`: read, written | 4333, 24296 MiB |
| speed, both ways | 107 MB/s |
| requests | 663 a second, 158 KiB each |
| busy | 24% of the time |
| queue depth while busy | 5.7 |
