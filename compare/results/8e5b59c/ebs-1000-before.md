xf /mnt/ebs/xf-pauses/store retained=200000 timeline=results/ebs-1000-main.csv batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 90171 | 256.5 | 14.8 | 3932.2 | 12320.8 | 106171.8 |
| begin | 90171 | 0.7 | 0.6 | 2.1 | 4.0 | 38.3 |
| `get` that finds a value | 143465 | 30.5 | 1.7 | 884.7 | 1605.6 | 5005.9 |
| `get` that finds none | 20536 | 26.9 | 20.0 | 75.8 | 950.3 | 1749.7 |
| scan of a prefix | 32020 | 401.3 | 49.2 | 2424.8 | 3080.2 | 5147.9 |
| buffer the writes of a record | 100000 | 1.4 | 0.6 | 6.7 | 14.1 | 27.0 |
| commit | 90171 | 57.1 | 9.2 | 950.3 | 7077.9 | 106168.2 |
| in it, `apply` of a record | 99997 | 47.8 | 8.4 | 933.9 | 2064.4 | 43214.4 |
| in it, `apply` that ends a cycle | 3 | 77740.0 | 77594.6 | 81594.8 | 81594.8 | 81594.8 |
| in it, `publish` | 3 | 24088.9 | 24569.6 | 24569.6 | 24569.6 | 24569.6 |
| record, from arrival to commit | 100000 | 1148.9 | 75.8 | 21495.8 | 81788.9 | 108806.5 |

Slowest transactions, in milliseconds, and the second they ended at: 106.2 at 61.8, 99.8 at 95.7, 99.6 at 27.9, 46.5 at 0.3, 43.2 at 34.3, 38.3 at 36.3, 37.8 at 2.5, 35.9 at 99.6, 35.5 at 66.0, 34.2 at 98.2.

| | fill | steady |
|---|---|---|
| seconds | 152.3 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 23168 MiB | 634 MiB |
| written, as Linux sent to the disk | 23175 MiB | 634 MiB |
| read from the disk | 2269 MiB | 633 MiB |
| CPU seconds, all threads | 108.2 | 7.1 |
| slowest transaction, milliseconds | 118.9 | 106.2 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 4324 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.29 |
| files at the end | 1715 MiB |
| memory at most | 293 MiB |
| calls of merge operators | 2672546 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 264.5 s |
| of that, counted by Linux as waiting for a disk | 49.4 s |
| CPU time, all threads | 119.8 s |
| `nvme1n1`: read, written | 4005, 23955 MiB |
| speed, both ways | 111 MB/s |
| requests | 690 a second, 157 KiB each |
| busy | 26% of the time |
| queue depth while busy | 5.5 |
