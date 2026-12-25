xf /mnt/ebs/xf-pauses-e/store retained=200000 helper=1 batch=32 timeline=results/ebs-fast-format.csv records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12500 | 2465.5 | 1867.8 | 7471.1 | 26738.7 | 527608.3 |
| begin | 12500 | 1.8 | 1.2 | 1.9 | 262.1 | 2934.9 |
| `get` that finds a value | 573967 | 10.8 | 1.4 | 50.2 | 917.5 | 2850.7 |
| `get` that finds none | 82025 | 3.2 | 2.1 | 21.0 | 47.1 | 1227.8 |
| scan of a prefix | 127988 | 127.1 | 16.4 | 1572.9 | 2162.7 | 4692.6 |
| buffer the writes of a record | 400000 | 1.6 | 0.8 | 8.4 | 19.5 | 119.9 |
| commit | 12500 | 591.6 | 294.9 | 753.7 | 24117.2 | 527210.4 |
| in it, `apply` of a record | 399989 | 17.6 | 5.9 | 37.9 | 196.6 | 526859.2 |
| in it, `apply` that ends a cycle | 11 | 191.4 | 180.2 | 279.7 | 279.7 | 279.7 |
| in it, `publish` | 11 | 17437.7 | 17825.8 | 18555.9 | 18555.9 | 18555.9 |

Slowest transactions, in milliseconds, and the second they ended at: 527.6 at 17.8, 502.1 at 10.1, 454.4 at 27.9, 437.7 at 20.4, 320.5 at 25.4, 300.1 at 30.2, 287.1 at 15.0, 159.9 at 12.5, 125.1 at 7.2, 72.9 at 4.3.

| | fill | steady |
|---|---|---|
| seconds | 158.1 | 31.1 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13773 MiB | 1556 MiB |
| written, as Linux sent to the disk | 13799 MiB | 1559 MiB |
| read from the disk | 322 MiB | 507 MiB |
| CPU seconds, all threads | 134.2 | 22.6 |
| slowest transaction, milliseconds | 1772.1 | 527.6 |

| steady | |
|---|---|
| records a second, elapsed | 12864 |
| records a second, in the engine | 12979 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.48 |
| files at the end | 261, 1051 MiB |
| memory at most | 276 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 195.9 s |
| of that, counted by Linux as waiting for a disk | 33.6 s |
| CPU time, all threads | 160.7 s |
| `nvme1n1`: read, written | 1195, 15645 MiB |
| speed, both ways | 90 MB/s |
| requests | 689 a second, 128 KiB each |
| busy | 40% of the time |
| queue depth while busy | 3.3 |
