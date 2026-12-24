xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-fast-b-1-before.csv records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12500 | 2705.9 | 2031.6 | 8650.8 | 26738.7 | 606590.7 |
| begin | 12500 | 1.9 | 1.4 | 2.5 | 344.1 | 517.3 |
| `get` that finds a value | 573967 | 11.6 | 1.6 | 51.2 | 999.4 | 4196.4 |
| `get` that finds none | 82025 | 3.7 | 2.6 | 24.1 | 51.2 | 4047.7 |
| scan of a prefix | 127988 | 136.4 | 20.5 | 1638.4 | 2555.9 | 6876.8 |
| buffer the writes of a record | 400000 | 1.9 | 0.9 | 9.5 | 20.5 | 88.1 |
| commit | 12500 | 692.7 | 352.3 | 917.5 | 24641.5 | 606151.3 |
| in it, `apply` of a record | 399989 | 20.7 | 7.3 | 47.1 | 221.2 | 605757.8 |
| in it, `apply` that ends a cycle | 11 | 226.2 | 217.1 | 328.6 | 328.6 | 328.6 |
| in it, `publish` | 11 | 17868.3 | 17825.8 | 18967.5 | 18967.5 | 18967.5 |

Slowest transactions, in milliseconds, and the second they ended at: 606.6 at 19.4, 589.5 at 11.2, 506.9 at 22.4, 505.4 at 30.6, 319.4 at 27.8, 315.0 at 16.3, 303.7 at 33.1, 226.6 at 8.2, 201.4 at 13.7, 41.5 at 25.0.

| | fill | steady |
|---|---|---|
| seconds | 175.9 | 34.2 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13773 MiB | 1556 MiB |
| written, as Linux sent to the disk | 13799 MiB | 1559 MiB |
| read from the disk | 318 MiB | 504 MiB |
| CPU seconds, all threads | 156.8 | 26.4 |
| slowest transaction, milliseconds | 1940.6 | 606.6 |

| steady | |
|---|---|
| records a second, elapsed | 11711 |
| records a second, in the engine | 11826 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.48 |
| files at the end | 261, 1051 MiB |
| memory at most | 277 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 217.2 s |
| of that, counted by Linux as waiting for a disk | 34.6 s |
| CPU time, all threads | 188.0 s |
| `nvme1n1`: read, written | 1184, 15637 MiB |
| speed, both ways | 81 MB/s |
| requests | 618 a second, 128 KiB each |
| busy | 37% of the time |
| queue depth while busy | 3.2 |
