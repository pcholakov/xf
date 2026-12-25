xf /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/follower-xf.csv helper=1 records=400000 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 5378.3 | 4587.5 | 15204.4 | 17825.8 | 20379.1 |
| begin | 3125 | 4.4 | 1.5 | 10.8 | 704.5 | 2530.1 |
| `get` that finds a value | 573967 | 5.1 | 1.3 | 90.1 | 368.6 | 2611.4 |
| `get` that finds none | 82025 | 2.8 | 2.0 | 18.9 | 108.5 | 2410.5 |
| scan of a prefix | 127988 | 52.1 | 15.9 | 475.1 | 852.0 | 4007.8 |
| buffer the writes of a record | 400000 | 1.7 | 0.8 | 8.4 | 17.9 | 95.5 |
| commit | 3125 | 2025.5 | 1114.1 | 11534.3 | 13893.6 | 15318.0 |
| in it, `apply` of a record | 399989 | 15.4 | 5.9 | 51.2 | 1212.4 | 5310.6 |
| in it, `apply` that ends a cycle | 11 | 186.7 | 172.0 | 274.2 | 274.2 | 274.2 |

Slowest transactions, in milliseconds, and the second they ended at: 20.4 at 0.1, 19.1 at 0.0, 17.8 at 16.4, 17.7 at 0.2, 17.6 at 15.8, 17.1 at 15.8, 16.9 at 9.4, 16.5 at 9.4, 16.4 at 9.1, 16.4 at 0.5.

| | fill | steady |
|---|---|---|
| seconds | 106.8 | 17.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13414 MiB | 1487 MiB |
| written, as Linux sent to the disk | 13440 MiB | 1490 MiB |
| read from the disk | 418 MiB | 544 MiB |
| CPU seconds, all threads | 137.9 | 20.9 |
| slowest transaction, milliseconds | 19.8 | 20.4 |

| steady | |
|---|---|
| records a second, elapsed | 23518 |
| records a second, in the engine | 23799 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.28 |
| files at the end | 264, 1062 MiB |
| memory at most | 277 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 127.9 s |
| of that, counted by Linux as waiting for a disk | 3.9 s |
| CPU time, all threads | 162.5 s |
| `nvme2n1`: read, written | 1346, 15206 MiB |
| speed, both ways | 136 MB/s |
| requests | 1539 a second, 86 KiB each |
| busy | 8% of the time |
| queue depth while busy | 4.3 |
