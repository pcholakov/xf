xf /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/hard-xf.csv helper=1 records=400000 batch=2 random=100

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 107.9 | 25.6 | 1146.9 | 1998.8 | 5895.7 |
| begin | 200000 | 0.7 | 0.5 | 1.5 | 14.1 | 2529.5 |
| `get` that finds a value | 573967 | 11.6 | 1.3 | 286.7 | 426.0 | 2604.1 |
| `get` that finds none | 82025 | 3.3 | 2.0 | 17.9 | 319.5 | 821.7 |
| scan of a prefix | 127988 | 75.2 | 16.9 | 639.0 | 983.0 | 4811.5 |
| buffer the writes of a record | 400000 | 1.1 | 0.6 | 5.9 | 13.8 | 112.8 |
| commit | 200000 | 22.0 | 17.4 | 77.8 | 737.3 | 4855.9 |
| in it, `apply` of a record | 399989 | 10.5 | 6.0 | 42.0 | 344.1 | 4838.7 |
| in it, `apply` that ends a cycle | 11 | 182.3 | 172.0 | 233.7 | 233.7 | 233.7 |

Slowest transactions, in milliseconds, and the second they ended at: 5.9 at 12.9, 5.3 at 18.3, 5.2 at 9.2, 4.9 at 11.7, 4.2 at 11.7, 4.1 at 0.6, 4.0 at 0.2, 3.9 at 3.7, 3.8 at 5.5, 3.6 at 0.2.

| | fill | steady |
|---|---|---|
| seconds | 96.1 | 21.9 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 22559 MiB | 2448 MiB |
| written, as Linux sent to the disk | 22603 MiB | 2452 MiB |
| read from the disk | 2757 MiB | 2142 MiB |
| CPU seconds, all threads | 119.1 | 20.4 |
| slowest transaction, milliseconds | 20.4 | 5.9 |

| steady | |
|---|---|
| records a second, elapsed | 18229 |
| records a second, in the engine | 18538 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.05 |
| files at the end | 264, 1795 MiB |
| memory at most | 279 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 2cddcf9367f42dea |
| contents | 8153498 pairs, digest f5723957ce5b99f2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 123.1 s |
| of that, counted by Linux as waiting for a disk | 8.8 s |
| CPU time, all threads | 143.5 s |
| `nvme2n1`: read, written | 6082, 25448 MiB |
| speed, both ways | 269 MB/s |
| requests | 3258 a second, 81 KiB each |
| busy | 19% of the time |
| queue depth while busy | 3.6 |
