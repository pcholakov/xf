xf /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/slow-paced-xf.csv records=400000 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 90635 | 305.3 | 53.2 | 2818.0 | 9175.0 | 232820.1 |
| begin | 90635 | 1.0 | 0.8 | 2.8 | 6.9 | 174.5 |
| `get` that finds a value | 143465 | 25.9 | 3.0 | 352.3 | 516.1 | 866.9 |
| `get` that finds none | 20536 | 131.4 | 112.6 | 294.9 | 401.4 | 657.7 |
| scan of a prefix | 32020 | 444.1 | 442.4 | 917.5 | 1179.6 | 1575.2 |
| buffer the writes of a record | 100000 | 1.5 | 0.8 | 6.7 | 13.1 | 306.7 |
| commit | 90635 | 75.0 | 34.8 | 319.5 | 1736.7 | 226261.4 |
| in it, `apply` of a record | 99997 | 60.6 | 31.2 | 262.1 | 835.6 | 50373.4 |
| in it, `apply` that ends a cycle | 3 | 211710.9 | 216143.4 | 216143.4 | 216143.4 | 216143.4 |
| in it, `publish` | 3 | 9942.2 | 9961.5 | 10455.5 | 10455.5 | 10455.5 |
| record, from arrival to commit | 100000 | 1955.5 | 129.0 | 35651.6 | 209715.2 | 244192.7 |

Slowest transactions, in milliseconds, and the second they ended at: 232.8 at 28.1, 225.6 at 61.9, 213.7 at 95.8, 50.4 at 27.8, 48.8 at 22.8, 46.1 at 24.8, 44.6 at 78.7, 44.3 at 71.8, 42.5 at 5.3, 40.8 at 18.0.

| | fill | steady |
|---|---|---|
| seconds | 360.4 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 23487 MiB | 565 MiB |
| written, as Linux sent to the disk | 23494 MiB | 565 MiB |
| read from the disk | 3168 MiB | 553 MiB |
| CPU seconds, all threads | 351.4 | 24.9 |
| slowest transaction, milliseconds | 247.9 | 232.8 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 3614 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.50 |
| files at the end | 1531 MiB |
| memory at most | 399 MiB |
| calls of merge operators | 4644393 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 468.5 s |
| of that, counted by Linux as waiting for a disk | 10.4 s |
| CPU time, all threads | 383.5 s |
| `nvme2n1`: read, written | 4710, 24207 MiB |
| speed, both ways | 65 MB/s |
| requests | 615 a second, 103 KiB each |
| busy | 3% of the time |
| queue depth while busy | 9.4 |
