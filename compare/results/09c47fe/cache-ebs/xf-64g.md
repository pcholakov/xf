xf /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=cache/xf-64g.csv helper=1 stagger=140000 batch=2 records=1000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 12000000 | 352.4 | 32.3 | 241.7 | 1474.6 | 75497.5 | 106954.8 | 185640.9 |
| begin | 12000000 | 0.9 | 0.5 | 0.8 | 2.1 | 18.4 | 737.3 | 14889.3 |
| `get` that finds a value | 34455675 | 4.8 | 1.5 | 17.4 | 34.8 | 58.4 | 1278.0 | 22222.1 |
| `get` that finds none | 4904391 | 3.3 | 2.3 | 3.9 | 23.6 | 43.0 | 704.5 | 10034.4 |
| scan of a prefix | 7680032 | 37.0 | 20.5 | 77.8 | 114.7 | 655.4 | 4587.5 | 20058.1 |
| buffer the writes of a record | 24000000 | 1.4 | 0.7 | 3.1 | 6.5 | 16.4 | 24.1 | 10855.7 |
| commit | 12000000 | 309.9 | 21.5 | 71.7 | 1310.7 | 75497.5 | 106954.8 | 185631.5 |
| in it, `apply` of a record | 23999292 | 153.7 | 8.1 | 30.2 | 655.4 | 61866.0 | 96469.0 | 185613.3 |
| in it, `apply` that ends a cycle | 708 | 367.7 | 294.9 | 368.6 | 2490.4 | 4519.8 | 4519.8 | 4519.8 |
| transaction of 128, while filling | 875213 | 18144.4 | 2883.6 | 73400.3 | 134217.7 | 171966.5 | 197132.3 | 261381.6 |

Slowest transactions, in milliseconds, and the second they ended at: 182.9 at 150.8, 154.4 at 126.0, 153.8 at 43.8, 151.5 at 88.3, 148.9 at 152.2, 148.8 at 172.3, 143.6 at 90.2, 140.7 at 130.6, 137.2 at 60.3, 134.5 at 38.7.

| | fill | steady |
|---|---|---|
| seconds | 670.2 | 180.0 |
| received, keys and values | 96758 MiB | 20876 MiB |
| written, as the program asked | 328209 MiB | 88415 MiB |
| written, as Linux sent to the disk | 328834 MiB | 88583 MiB |
| read from the disk | 0 MiB | 0 MiB |
| CPU seconds, all threads | 4215.1 | 1653.9 |
| slowest transaction, milliseconds | 261.4 | 185.6 |

| steady | |
|---|---|
| records a second, elapsed | 133297 |
| records a second, in the engine | 136219 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.24 |
| files at the end | 6648, 26573 MiB |
| memory at most | 6211 MiB |
| calls of merge operators | 80880251 |
| read | 59415751 found, 4904391 missing, digest 06c871a706b1792c |
| contents | 195882681 pairs, digest 964f7e81cbab748e |

| | |
|---|---|
| memory limit, and most used | 64G, 33433 MiB |
| time | 920.5 s |
| of that, counted by Linux as waiting for a disk | 481.5 s |
| CPU time, all threads | 5939.1 s |
| `nvme1n1`: read, written | 0, 425008 MiB |
| speed, both ways | 484 MB/s |
| requests | 2293 a second, 206 KiB each |
| busy | 92% of the time |
| queue depth while busy | 28.6 |
