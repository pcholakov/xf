xf /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/paced-xf.csv records=400000 batch=32 rate=4000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 13417 | 7748.6 | 6946.8 | 30933.0 | 65011.7 | 257256.7 |
| begin | 13417 | 5.8 | 5.5 | 11.8 | 84.0 | 313.2 |
| `get` that finds a value | 573967 | 21.2 | 2.6 | 225.3 | 466.9 | 846.4 |
| `get` that finds none | 82025 | 136.9 | 116.7 | 352.3 | 491.5 | 865.0 |
| scan of a prefix | 127988 | 411.4 | 409.6 | 868.4 | 1081.3 | 1608.4 |
| buffer the writes of a record | 400000 | 1.9 | 1.0 | 8.4 | 14.3 | 101.7 |
| commit | 13417 | 2018.2 | 1245.2 | 24641.5 | 58720.3 | 254717.0 |
| in it, `apply` of a record | 399989 | 61.2 | 31.7 | 262.1 | 573.4 | 56852.6 |
| in it, `apply` that ends a cycle | 11 | 211103.3 | 205520.9 | 244801.0 | 244801.0 | 244801.0 |
| in it, `publish` | 11 | 9995.9 | 9961.5 | 12374.3 | 12374.3 | 12374.3 |
| record, from arrival to commit | 400000 | 2176579.3 | 2348810.2 | 4563402.8 | 4655482.2 | 4655482.2 |

Slowest transactions, in milliseconds, and the second they ended at: 257.3 at 33.4, 255.4 at 69.3, 251.2 at 77.9, 231.6 at 16.0, 230.3 at 7.2, 221.0 at 86.5, 213.1 at 24.4, 209.5 at 51.7, 206.1 at 60.2, 205.8 at 95.3.

| | fill | steady |
|---|---|---|
| seconds | 365.1 | 104.4 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23487 MiB | 2365 MiB |
| written, as Linux sent to the disk | 23494 MiB | 2366 MiB |
| read from the disk | 3166 MiB | 2463 MiB |
| CPU seconds, all threads | 356.5 | 94.2 |
| slowest transaction, milliseconds | 249.5 | 257.3 |

| steady | |
|---|---|
| records a second, elapsed | 3833 |
| records a second, in the engine | 3848 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.80 |
| files at the end | 1755 MiB |
| memory at most | 398 MiB |
| calls of merge operators | 5041854 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 477.4 s |
| of that, counted by Linux as waiting for a disk | 15.7 s |
| CPU time, all threads | 457.7 s |
| `nvme2n1`: read, written | 6683, 26019 MiB |
| speed, both ways | 72 MB/s |
| requests | 792 a second, 89 KiB each |
| busy | 5% of the time |
| queue depth while busy | 7.3 |
