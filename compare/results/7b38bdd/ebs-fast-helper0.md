xf /mnt/ebs/xf-pauses/store retained=200000 helper=0 timeline=results/ebs-fast-helper0.csv batch=32 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12500 | 7218.4 | 6029.3 | 24117.2 | 39845.9 | 52871.6 |
| begin | 12500 | 1.4 | 1.4 | 2.2 | 14.6 | 40.2 |
| `get` that finds a value | 573967 | 14.0 | 1.6 | 671.7 | 1081.3 | 3043.7 |
| `get` that finds none | 82025 | 41.4 | 18.9 | 884.7 | 1212.4 | 5371.3 |
| scan of a prefix | 127988 | 404.8 | 44.0 | 2621.4 | 3473.4 | 5370.5 |
| buffer the writes of a record | 400000 | 1.8 | 0.8 | 8.7 | 20.5 | 234.4 |
| commit | 12500 | 2103.9 | 368.6 | 16252.9 | 24641.5 | 41079.5 |
| in it, `apply` of a record | 399989 | 64.7 | 11.0 | 1048.6 | 7995.4 | 15029.0 |
| in it, `apply` that ends a cycle | 11 | 6028.0 | 5898.2 | 9238.0 | 9238.0 | 9238.0 |
| in it, `publish` | 11 | 17562.3 | 17825.8 | 18724.0 | 18724.0 | 18724.0 |

Slowest transactions, in milliseconds, and the second they ended at: 52.9 at 1.2, 50.4 at 1.3, 47.0 at 0.3, 46.3 at 1.4, 43.7 at 15.1, 42.7 at 7.6, 41.9 at 30.7, 41.6 at 61.1, 40.4 at 36.8, 40.0 at 74.3.

| | fill | steady |
|---|---|---|
| seconds | 211.3 | 90.5 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23354 MiB | 2515 MiB |
| written, as Linux sent to the disk | 23399 MiB | 2520 MiB |
| read from the disk | 2238 MiB | 2276 MiB |
| CPU seconds, all threads | 103.1 | 23.5 |
| slowest transaction, milliseconds | 88.9 | 52.9 |

| steady | |
|---|---|
| records a second, elapsed | 4419 |
| records a second, in the engine | 4433 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.24 |
| files at the end | 261, 1789 MiB |
| memory at most | 259 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 314.5 s |
| of that, counted by Linux as waiting for a disk | 107.9 s |
| CPU time, all threads | 131.3 s |
| `nvme1n1`: read, written | 5629, 26333 MiB |
| speed, both ways | 107 MB/s |
| requests | 969 a second, 107 KiB each |
| busy | 56% of the time |
| queue depth while busy | 2.9 |
