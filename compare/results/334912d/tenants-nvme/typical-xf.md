xf /mnt/nvme/xf-together/store retained=200000 timeline=results/typical-xf.csv batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 119.3 | 37.9 | 835.6 | 2555.9 | 5704.5 |
| begin | 200000 | 0.5 | 0.5 | 1.1 | 1.9 | 40.7 |
| `get` that finds a value | 573967 | 4.6 | 1.3 | 42.0 | 294.9 | 505.0 |
| `get` that finds none | 82025 | 2.4 | 1.9 | 15.9 | 56.3 | 359.2 |
| scan of a prefix | 127988 | 44.1 | 15.4 | 385.0 | 671.7 | 1111.0 |
| buffer the writes of a record | 400000 | 1.1 | 0.5 | 5.1 | 12.3 | 270.2 |
| commit | 200000 | 74.2 | 21.5 | 540.7 | 2424.8 | 5697.7 |
| in it, `apply` of a record | 399989 | 36.5 | 10.0 | 294.9 | 1966.1 | 4786.6 |
| in it, `apply` that ends a cycle | 11 | 1061.0 | 983.0 | 2084.8 | 2084.8 | 2084.8 |
| in it, `publish` | 11 | 3007.7 | 3080.2 | 3496.4 | 3496.4 | 3496.4 |

Slowest transactions, in milliseconds, and the second they ended at: 5.7 at 1.9, 5.4 at 13.1, 4.8 at 13.1, 4.6 at 19.0, 4.6 at 6.1, 4.6 at 0.0, 4.6 at 14.5, 4.5 at 0.4, 4.4 at 7.9, 4.4 at 12.0.

| | fill | steady |
|---|---|---|
| seconds | 140.7 | 24.2 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13450 MiB | 1451 MiB |
| written, as Linux sent to the disk | 13476 MiB | 1453 MiB |
| read from the disk | 403 MiB | 537 MiB |
| CPU seconds, all threads | 131.9 | 20.6 |
| slowest transaction, milliseconds | 35.1 | 5.7 |

| steady | |
|---|---|
| records a second, elapsed | 16545 |
| records a second, in the engine | 16761 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.18 |
| files at the end | 264, 1062 MiB |
| memory at most | 279 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 169.0 s |
| of that, counted by Linux as waiting for a disk | 6.7 s |
| CPU time, all threads | 156.3 s |
| `nvme2n1`: read, written | 1321, 15203 MiB |
| speed, both ways | 103 MB/s |
| requests | 1158 a second, 86 KiB each |
| busy | 6% of the time |
| queue depth while busy | 4.7 |
