xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-fast-a-3-publish.csv files=0 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12500 | 2790.7 | 2293.8 | 12320.8 | 20971.5 | 39850.1 |
| begin | 12500 | 2.2 | 1.4 | 2.4 | 327.7 | 813.4 |
| `get` that finds a value | 573967 | 12.2 | 1.6 | 86.0 | 999.4 | 4432.2 |
| `get` that finds none | 82025 | 3.8 | 2.4 | 24.1 | 417.8 | 1565.5 |
| scan of a prefix | 127988 | 140.7 | 22.5 | 1736.7 | 2818.0 | 5776.4 |
| buffer the writes of a record | 400000 | 1.8 | 0.9 | 9.2 | 21.0 | 89.3 |
| commit | 12500 | 705.2 | 360.4 | 9437.2 | 13893.6 | 20374.2 |
| in it, `apply` of a record | 399989 | 21.5 | 7.3 | 56.3 | 2162.7 | 15040.1 |
| in it, `apply` that ends a cycle | 11 | 228.9 | 204.8 | 353.7 | 353.7 | 353.7 |

Slowest transactions, in milliseconds, and the second they ended at: 39.9 at 0.1, 36.3 at 0.3, 33.9 at 0.7, 32.0 at 0.2, 31.8 at 0.7, 27.1 at 0.2, 26.5 at 0.2, 22.7 at 0.9, 22.4 at 0.3, 21.9 at 1.3.

| | fill | steady |
|---|---|---|
| seconds | 174.0 | 35.2 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13414 MiB | 1487 MiB |
| written, as Linux sent to the disk | 13440 MiB | 1490 MiB |
| read from the disk | 418 MiB | 542 MiB |
| CPU seconds, all threads | 162.8 | 26.0 |
| slowest transaction, milliseconds | 33.9 | 39.9 |

| steady | |
|---|---|
| records a second, elapsed | 11360 |
| records a second, in the engine | 11466 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.28 |
| files at the end | 264, 1062 MiB |
| memory at most | 275 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 216.8 s |
| of that, counted by Linux as waiting for a disk | 32.0 s |
| CPU time, all threads | 193.5 s |
| `nvme1n1`: read, written | 1338, 15201 MiB |
| speed, both ways | 80 MB/s |
| requests | 630 a second, 124 KiB each |
| busy | 37% of the time |
| queue depth while busy | 3.2 |
