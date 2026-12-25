xf /mnt/ebs/xf-compare/store retained=200000 timeline=results-after/ebs/follower-xf.csv records=400000 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 26820.0 | 23593.0 | 79691.8 | 121634.8 | 137712.5 |
| begin | 3125 | 23.9 | 20.0 | 106.5 | 262.1 | 420.5 |
| `get` that finds a value | 573967 | 16.2 | 1.7 | 802.8 | 1081.3 | 2566.4 |
| `get` that finds none | 82025 | 46.4 | 17.9 | 950.3 | 1179.6 | 1972.0 |
| scan of a prefix | 127988 | 383.4 | 45.1 | 2752.5 | 3538.9 | 7499.4 |
| buffer the writes of a record | 400000 | 2.3 | 1.1 | 11.0 | 23.0 | 127.8 |
| commit | 3125 | 6605.9 | 1146.9 | 54526.0 | 109051.9 | 112568.8 |
| in it, `apply` of a record | 399989 | 48.5 | 7.7 | 983.0 | 1933.3 | 40495.2 |
| in it, `apply` that ends a cycle | 11 | 77447.9 | 77594.6 | 81899.2 | 81899.2 | 81899.2 |
| in it, `publish` | 11 | 23931.9 | 24117.2 | 26083.6 | 26083.6 | 26083.6 |

Slowest transactions, in milliseconds, and the second they ended at: 137.7 at 5.2, 129.2 at 49.7, 123.2 at 77.0, 121.0 at 57.2, 119.1 at 13.9, 118.5 at 26.9, 117.9 at 63.3, 117.9 at 19.9, 115.5 at 34.9, 115.3 at 42.6.

| | fill | steady |
|---|---|---|
| seconds | 169.2 | 84.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23587 MiB | 2276 MiB |
| written, as Linux sent to the disk | 23594 MiB | 2276 MiB |
| read from the disk | 2830 MiB | 2122 MiB |
| CPU seconds, all threads | 120.2 | 24.6 |
| slowest transaction, milliseconds | 94.9 | 137.7 |

| steady | |
|---|---|
| records a second, elapsed | 4761 |
| records a second, in the engine | 4773 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.54 |
| files at the end | 1765 MiB |
| memory at most | 292 MiB |
| calls of merge operators | 5089405 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 265.3 s |
| of that, counted by Linux as waiting for a disk | 79.8 s |
| CPU time, all threads | 149.3 s |
| `nvme1n1`: read, written | 6064, 26030 MiB |
| speed, both ways | 127 MB/s |
| requests | 979 a second, 126 KiB each |
| busy | 42% of the time |
| queue depth while busy | 4.1 |
