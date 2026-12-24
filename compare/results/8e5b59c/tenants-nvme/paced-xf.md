xf /mnt/nvme/xf-compare/tenants/store retained=200000 timeline=results-tenants/nvme/paced-xf.csv batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 99710 | 102.5 | 35.8 | 1179.6 | 2293.8 | 6368.3 |
| begin | 99710 | 2.8 | 3.6 | 4.0 | 4.7 | 61.0 |
| `get` that finds a value | 143465 | 11.4 | 5.5 | 159.7 | 368.6 | 798.1 |
| `get` that finds none | 20536 | 27.6 | 22.5 | 73.7 | 327.7 | 469.2 |
| scan of a prefix | 32020 | 109.2 | 39.9 | 688.1 | 983.0 | 1281.6 |
| buffer the writes of a record | 100000 | 2.1 | 1.5 | 6.1 | 9.7 | 111.3 |
| commit | 99710 | 40.4 | 21.0 | 286.7 | 2162.7 | 6363.3 |
| in it, `apply` of a record | 99997 | 39.0 | 20.0 | 286.7 | 2162.7 | 4135.8 |
| in it, `apply` that ends a cycle | 3 | 2090.2 | 1179.6 | 4254.5 | 4254.5 | 4254.5 |
| in it, `publish` | 3 | 2667.3 | 2490.4 | 3423.0 | 3423.0 | 3423.0 |
| record, from arrival to commit | 100000 | 175.2 | 100.4 | 1376.3 | 2490.4 | 8601.9 |

Slowest transactions, in milliseconds, and the second they ended at: 6.4 at 30.0, 4.7 at 63.8, 4.4 at 78.8, 4.1 at 97.7, 4.1 at 79.7, 4.0 at 68.6, 3.9 at 1.8, 3.7 at 7.3, 3.4 at 35.8, 3.4 at 63.8.

| | fill | steady |
|---|---|---|
| seconds | 114.5 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 23354 MiB | 648 MiB |
| written, as Linux sent to the disk | 23399 MiB | 649 MiB |
| read from the disk | 2236 MiB | 576 MiB |
| CPU seconds, all threads | 100.8 | 8.5 |
| slowest transaction, milliseconds | 27.6 | 6.4 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 9786 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.46 |
| files at the end | 228, 1573 MiB |
| memory at most | 253 MiB |
| calls of merge operators | 2672546 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 219.6 s |
| of that, counted by Linux as waiting for a disk | 10.5 s |
| CPU time, all threads | 113.4 s |
| `nvme2n1`: read, written | 3899, 24410 MiB |
| speed, both ways | 135 MB/s |
| requests | 1444 a second, 91 KiB each |
| busy | 6% of the time |
| queue depth while busy | 5.3 |
