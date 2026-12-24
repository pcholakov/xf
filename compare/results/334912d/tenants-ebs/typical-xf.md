xf /mnt/ebs/xf-together/store retained=200000 timeline=results-ebs/typical-xf.csv batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 232.3 | 42.0 | 2621.4 | 8912.9 | 25107.5 |
| begin | 200000 | 0.6 | 0.5 | 1.6 | 2.1 | 36.6 |
| `get` that finds a value | 573967 | 11.1 | 1.4 | 46.1 | 966.7 | 4730.4 |
| `get` that finds none | 82025 | 3.4 | 2.1 | 18.9 | 50.2 | 1149.9 |
| scan of a prefix | 127988 | 133.2 | 20.0 | 1671.2 | 2359.3 | 6479.2 |
| buffer the writes of a record | 400000 | 1.2 | 0.6 | 6.0 | 14.6 | 552.9 |
| commit | 200000 | 110.8 | 24.6 | 950.3 | 8388.6 | 24548.4 |
| in it, `apply` of a record | 399989 | 54.2 | 11.0 | 335.9 | 7995.4 | 13580.0 |
| in it, `apply` that ends a cycle | 11 | 5493.2 | 5505.0 | 7352.9 | 7352.9 | 7352.9 |
| in it, `publish` | 11 | 17289.2 | 17301.5 | 18344.3 | 18344.3 | 18344.3 |

Slowest transactions, in milliseconds, and the second they ended at: 25.1 at 20.8, 24.6 at 5.5, 23.9 at 39.2, 23.5 at 17.0, 23.4 at 42.9, 23.0 at 24.4, 22.8 at 9.8, 22.6 at 28.8, 22.5 at 13.6, 22.1 at 32.2.

| | fill | steady |
|---|---|---|
| seconds | 196.1 | 46.8 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13450 MiB | 1451 MiB |
| written, as Linux sent to the disk | 13476 MiB | 1453 MiB |
| read from the disk | 400 MiB | 532 MiB |
| CPU seconds, all threads | 136.2 | 23.0 |
| slowest transaction, milliseconds | 53.8 | 25.1 |

| steady | |
|---|---|
| records a second, elapsed | 8539 |
| records a second, in the engine | 8609 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.18 |
| files at the end | 264, 1062 MiB |
| memory at most | 280 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 250.0 s |
| of that, counted by Linux as waiting for a disk | 51.2 s |
| CPU time, all threads | 163.3 s |
| `nvme1n1`: read, written | 1315, 15205 MiB |
| speed, both ways | 69 MB/s |
| requests | 544 a second, 124 KiB each |
| busy | 33% of the time |
| queue depth while busy | 3.1 |
