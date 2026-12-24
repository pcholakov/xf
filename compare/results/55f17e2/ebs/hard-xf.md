xf /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/hard-xf.csv helper=1 records=400000 batch=2 random=100

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 326.3 | 28.2 | 3670.0 | 5898.2 | 12119.8 |
| begin | 200000 | 0.7 | 0.5 | 1.4 | 14.3 | 831.0 |
| `get` that finds a value | 573967 | 43.4 | 1.5 | 901.1 | 1179.6 | 5009.5 |
| `get` that finds none | 82025 | 7.1 | 2.4 | 24.6 | 917.5 | 7682.2 |
| scan of a prefix | 127988 | 265.7 | 22.5 | 1966.1 | 2883.6 | 6033.0 |
| buffer the writes of a record | 400000 | 1.3 | 0.6 | 6.7 | 18.4 | 266.2 |
| commit | 200000 | 25.6 | 20.0 | 86.0 | 639.0 | 10569.4 |
| in it, `apply` of a record | 399989 | 12.2 | 6.9 | 48.1 | 286.7 | 10562.7 |
| in it, `apply` that ends a cycle | 11 | 280.8 | 188.4 | 1117.8 | 1117.8 | 1117.8 |

Slowest transactions, in milliseconds, and the second they ended at: 12.1 at 0.2, 10.7 at 0.3, 10.6 at 62.3, 10.3 at 0.1, 10.1 at 62.9, 10.0 at 2.0, 10.0 at 62.4, 10.0 at 62.3, 9.9 at 2.1, 9.6 at 0.6.

| | fill | steady |
|---|---|---|
| seconds | 193.2 | 65.7 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 22559 MiB | 2448 MiB |
| written, as Linux sent to the disk | 22603 MiB | 2452 MiB |
| read from the disk | 2746 MiB | 2134 MiB |
| CPU seconds, all threads | 126.2 | 24.7 |
| slowest transaction, milliseconds | 50.6 | 12.1 |

| steady | |
|---|---|
| records a second, elapsed | 6086 |
| records a second, in the engine | 6129 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.05 |
| files at the end | 264, 1795 MiB |
| memory at most | 273 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 2cddcf9367f42dea |
| contents | 8153498 pairs, digest f5723957ce5b99f2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 272.0 s |
| of that, counted by Linux as waiting for a disk | 73.2 s |
| CPU time, all threads | 155.7 s |
| `nvme1n1`: read, written | 6059, 25464 MiB |
| speed, both ways | 122 MB/s |
| requests | 1108 a second, 107 KiB each |
| busy | 61% of the time |
| queue depth while busy | 3.0 |
