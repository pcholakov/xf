xf /mnt/nvme/xf-compare/store retained=200000 timeline=results-after/nvme/follower-xf.csv records=400000 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 8967.4 | 6946.8 | 31981.6 | 75497.5 | 78659.6 |
| begin | 3125 | 19.9 | 18.4 | 49.2 | 200.7 | 265.6 |
| `get` that finds a value | 573967 | 6.4 | 1.5 | 127.0 | 319.5 | 709.2 |
| `get` that finds none | 82025 | 20.1 | 15.4 | 155.6 | 368.6 | 810.6 |
| scan of a prefix | 127988 | 82.0 | 30.2 | 557.1 | 884.7 | 1296.0 |
| buffer the writes of a record | 400000 | 1.8 | 0.9 | 8.7 | 16.1 | 152.4 |
| commit | 3125 | 3660.5 | 1032.2 | 26214.4 | 73400.3 | 75384.8 |
| in it, `apply` of a record | 399989 | 26.4 | 6.9 | 184.3 | 704.5 | 25371.7 |
| in it, `apply` that ends a cycle | 11 | 55624.7 | 56623.1 | 57119.1 | 57119.1 | 57119.1 |
| in it, `publish` | 11 | 10924.7 | 10747.9 | 13472.8 | 13472.8 | 13472.8 |

Slowest transactions, in milliseconds, and the second they ended at: 78.7 at 1.7, 78.1 at 4.3, 76.8 at 16.3, 75.5 at 23.3, 74.9 at 11.4, 73.5 at 6.5, 72.9 at 18.8, 72.7 at 20.9, 72.5 at 8.8, 72.4 at 25.7.

| | fill | steady |
|---|---|---|
| seconds | 123.5 | 28.2 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23587 MiB | 2276 MiB |
| written, as Linux sent to the disk | 23594 MiB | 2276 MiB |
| read from the disk | 2825 MiB | 2151 MiB |
| CPU seconds, all threads | 115.0 | 19.6 |
| slowest transaction, milliseconds | 70.5 | 78.7 |

| steady | |
|---|---|
| records a second, elapsed | 14177 |
| records a second, in the engine | 14274 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.54 |
| files at the end | 1765 MiB |
| memory at most | 296 MiB |
| calls of merge operators | 5089405 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 156.6 s |
| of that, counted by Linux as waiting for a disk | 11.4 s |
| CPU time, all threads | 138.5 s |
| `nvme2n1`: read, written | 6090, 26028 MiB |
| speed, both ways | 215 MB/s |
| requests | 2329 a second, 90 KiB each |
| busy | 12% of the time |
| queue depth while busy | 8.2 |
