xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-fast-c-3-publish.csv files=0 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12500 | 2791.1 | 2293.8 | 12058.6 | 18874.4 | 32992.2 |
| begin | 12500 | 2.5 | 1.4 | 2.9 | 335.9 | 2996.9 |
| `get` that finds a value | 573967 | 12.4 | 1.7 | 499.7 | 966.7 | 3890.8 |
| `get` that finds none | 82025 | 4.0 | 2.6 | 24.6 | 188.4 | 3309.2 |
| scan of a prefix | 127988 | 139.8 | 23.6 | 1671.2 | 2490.4 | 6569.1 |
| buffer the writes of a record | 400000 | 1.8 | 0.9 | 9.5 | 21.5 | 357.9 |
| commit | 12500 | 700.4 | 385.0 | 9175.0 | 13893.6 | 19661.6 |
| in it, `apply` of a record | 399989 | 21.3 | 7.9 | 59.4 | 2064.4 | 14998.9 |
| in it, `apply` that ends a cycle | 11 | 234.8 | 221.2 | 320.7 | 320.7 | 320.7 |

Slowest transactions, in milliseconds, and the second they ended at: 33.0 at 0.1, 28.8 at 0.6, 28.7 at 0.2, 26.0 at 0.2, 25.8 at 0.1, 25.3 at 0.6, 24.1 at 0.2, 20.9 at 19.8, 19.9 at 0.3, 19.6 at 0.3.

| | fill | steady |
|---|---|---|
| seconds | 176.8 | 35.2 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13414 MiB | 1487 MiB |
| written, as Linux sent to the disk | 13440 MiB | 1490 MiB |
| read from the disk | 417 MiB | 546 MiB |
| CPU seconds, all threads | 167.1 | 27.1 |
| slowest transaction, milliseconds | 34.6 | 33.0 |

| steady | |
|---|---|
| records a second, elapsed | 11350 |
| records a second, in the engine | 11465 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.28 |
| files at the end | 264, 1062 MiB |
| memory at most | 274 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 219.6 s |
| of that, counted by Linux as waiting for a disk | 31.4 s |
| CPU time, all threads | 199.0 s |
| `nvme1n1`: read, written | 1340, 15201 MiB |
| speed, both ways | 79 MB/s |
| requests | 624 a second, 124 KiB each |
| busy | 37% of the time |
| queue depth while busy | 3.2 |
