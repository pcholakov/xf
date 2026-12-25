xf /mnt/nvme/xf-compare/store retained=200000 timeline=results-after/nvme/slow-paced-xf.csv records=400000 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 98955 | 90.5 | 15.9 | 1146.9 | 2293.8 | 71622.4 |
| begin | 98955 | 0.9 | 0.8 | 2.5 | 5.4 | 141.9 |
| `get` that finds a value | 143465 | 11.7 | 2.3 | 147.5 | 368.6 | 753.6 |
| `get` that finds none | 20536 | 18.8 | 18.4 | 49.2 | 376.8 | 510.9 |
| scan of a prefix | 32020 | 109.8 | 35.8 | 737.3 | 1032.2 | 1360.8 |
| buffer the writes of a record | 100000 | 1.4 | 0.7 | 6.3 | 11.5 | 277.9 |
| commit | 98955 | 31.9 | 9.2 | 188.4 | 1310.7 | 71617.3 |
| in it, `apply` of a record | 99997 | 28.8 | 8.7 | 180.2 | 573.4 | 26570.3 |
| in it, `apply` that ends a cycle | 3 | 58442.4 | 59768.8 | 60115.4 | 60115.4 | 60115.4 |
| in it, `publish` | 3 | 11058.3 | 10747.9 | 12823.1 | 12823.1 | 12823.1 |
| record, from arrival to commit | 100000 | 294.3 | 73.7 | 3014.7 | 42991.6 | 73093.0 |

Slowest transactions, in milliseconds, and the second they ended at: 71.6 at 61.8, 69.9 at 95.7, 67.0 at 27.9, 26.6 at 36.3, 21.5 at 70.2, 19.6 at 28.3, 17.0 at 34.4, 16.9 at 99.2, 16.4 at 2.4, 15.8 at 65.4.

| | fill | steady |
|---|---|---|
| seconds | 126.7 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 23587 MiB | 553 MiB |
| written, as Linux sent to the disk | 23594 MiB | 553 MiB |
| read from the disk | 2828 MiB | 528 MiB |
| CPU seconds, all threads | 118.1 | 6.7 |
| slowest transaction, milliseconds | 71.7 | 71.6 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 11167 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.36 |
| files at the end | 1619 MiB |
| memory at most | 272 MiB |
| calls of merge operators | 4643326 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 231.7 s |
| of that, counted by Linux as waiting for a disk | 9.1 s |
| CPU time, all threads | 128.8 s |
| `nvme2n1`: read, written | 4345, 24295 MiB |
| speed, both ways | 130 MB/s |
| requests | 1219 a second, 104 KiB each |
| busy | 6% of the time |
| queue depth while busy | 10.7 |
