xf /mnt/nvme/xf-compare/store retained=200000 timeline=results-after/nvme/busy-xf.csv records=400000 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 594.9 | 409.6 | 2490.4 | 14942.2 | 70641.2 |
| begin | 50000 | 1.5 | 1.4 | 3.6 | 13.6 | 50.5 |
| `get` that finds a value | 573967 | 8.8 | 1.8 | 129.0 | 319.5 | 829.8 |
| `get` that finds none | 82025 | 20.4 | 15.6 | 155.6 | 360.4 | 694.0 |
| scan of a prefix | 127988 | 83.4 | 30.7 | 557.1 | 868.4 | 1479.2 |
| buffer the writes of a record | 400000 | 1.5 | 0.8 | 6.4 | 14.6 | 186.3 |
| commit | 50000 | 233.2 | 73.7 | 1114.1 | 14417.9 | 70576.8 |
| in it, `apply` of a record | 399989 | 26.9 | 7.4 | 180.2 | 671.7 | 25781.6 |
| in it, `apply` that ends a cycle | 11 | 56151.8 | 56623.1 | 57476.7 | 57476.7 | 57476.7 |
| in it, `publish` | 11 | 10835.5 | 10747.9 | 13427.3 | 13427.3 | 13427.3 |

Slowest transactions, in milliseconds, and the second they ended at: 70.6 at 24.8, 69.2 at 14.8, 69.0 at 12.1, 68.6 at 4.6, 67.5 at 6.9, 67.2 at 1.8, 66.8 at 17.3, 66.7 at 27.4, 66.6 at 9.4, 65.7 at 20.0.

| | fill | steady |
|---|---|---|
| seconds | 123.2 | 30.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23587 MiB | 2276 MiB |
| written, as Linux sent to the disk | 23594 MiB | 2276 MiB |
| read from the disk | 2826 MiB | 2144 MiB |
| CPU seconds, all threads | 114.9 | 21.4 |
| slowest transaction, milliseconds | 70.4 | 70.6 |

| steady | |
|---|---|
| records a second, elapsed | 13316 |
| records a second, in the engine | 13447 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.54 |
| files at the end | 1765 MiB |
| memory at most | 294 MiB |
| calls of merge operators | 4954607 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 158.2 s |
| of that, counted by Linux as waiting for a disk | 12.3 s |
| CPU time, all threads | 140.2 s |
| `nvme2n1`: read, written | 6081, 26028 MiB |
| speed, both ways | 213 MB/s |
| requests | 2302 a second, 90 KiB each |
| busy | 12% of the time |
| queue depth while busy | 8.2 |
