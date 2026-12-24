xf /mnt/ebs/xf-together/store retained=200000 timeline=results-ebs/paced-xf.csv batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 95471 | 158.6 | 18.9 | 2818.0 | 8257.5 | 25117.3 |
| begin | 95471 | 0.8 | 0.7 | 4.0 | 5.0 | 35.5 |
| `get` that finds a value | 143465 | 16.4 | 1.9 | 868.4 | 1081.3 | 2926.6 |
| `get` that finds none | 20536 | 3.8 | 2.6 | 21.0 | 57.3 | 1031.2 |
| scan of a prefix | 32020 | 206.8 | 34.8 | 1966.1 | 2818.0 | 3992.9 |
| buffer the writes of a record | 100000 | 1.4 | 0.7 | 6.3 | 18.4 | 81.1 |
| commit | 95471 | 61.6 | 13.3 | 409.6 | 8126.5 | 24686.2 |
| in it, `apply` of a record | 99997 | 57.4 | 13.1 | 327.7 | 7995.4 | 10225.6 |
| in it, `apply` that ends a cycle | 3 | 6112.2 | 5767.2 | 7336.2 | 7336.2 | 7336.2 |
| in it, `publish` | 3 | 17095.5 | 17301.5 | 17347.1 | 17347.1 | 17347.1 |
| record, from arrival to commit | 100000 | 446.9 | 79.9 | 7864.3 | 20447.2 | 33926.2 |

Slowest transactions, in milliseconds, and the second they ended at: 25.1 at 63.9, 24.7 at 30.0, 22.0 at 97.7, 20.5 at 0.2, 19.8 at 0.3, 17.7 at 1.9, 13.1 at 2.0, 13.0 at 0.3, 12.7 at 3.5, 11.9 at 0.5.

| | fill | steady |
|---|---|---|
| seconds | 195.5 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 13450 MiB | 355 MiB |
| written, as Linux sent to the disk | 13476 MiB | 355 MiB |
| read from the disk | 398 MiB | 174 MiB |
| CPU seconds, all threads | 136.3 | 7.2 |
| slowest transaction, milliseconds | 53.6 | 25.1 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 6602 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.08 |
| files at the end | 230, 913 MiB |
| memory at most | 272 MiB |
| calls of merge operators | 2672546 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 302.1 s |
| of that, counted by Linux as waiting for a disk | 39.9 s |
| CPU time, all threads | 147.6 s |
| `nvme1n1`: read, written | 899, 14083 MiB |
| speed, both ways | 52 MB/s |
| requests | 362 a second, 140 KiB each |
| busy | 22% of the time |
| queue depth while busy | 3.4 |
