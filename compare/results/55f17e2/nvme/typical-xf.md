xf /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/typical-xf.csv helper=1 records=400000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 84.7 | 26.1 | 884.7 | 2228.2 | 5597.7 |
| begin | 200000 | 0.8 | 0.5 | 1.7 | 14.6 | 2654.0 |
| `get` that finds a value | 573967 | 5.4 | 1.4 | 92.2 | 360.4 | 2476.3 |
| `get` that finds none | 82025 | 2.6 | 1.9 | 18.9 | 60.4 | 402.9 |
| scan of a prefix | 127988 | 51.4 | 15.9 | 458.8 | 835.6 | 3834.3 |
| buffer the writes of a record | 400000 | 1.1 | 0.6 | 5.6 | 13.6 | 374.8 |
| commit | 200000 | 32.2 | 17.9 | 491.5 | 2031.6 | 5577.7 |
| in it, `apply` of a record | 399989 | 15.6 | 6.1 | 61.4 | 1179.6 | 5571.0 |
| in it, `apply` that ends a cycle | 11 | 205.2 | 172.0 | 364.7 | 364.7 | 364.7 |

Slowest transactions, in milliseconds, and the second they ended at: 5.6 at 6.4, 5.2 at 7.8, 4.9 at 1.9, 4.7 at 16.1, 4.7 at 16.4, 4.7 at 4.4, 4.5 at 1.5, 4.5 at 9.3, 4.4 at 16.5, 4.3 at 7.9.

| | fill | steady |
|---|---|---|
| seconds | 107.3 | 17.3 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13414 MiB | 1487 MiB |
| written, as Linux sent to the disk | 13440 MiB | 1490 MiB |
| read from the disk | 422 MiB | 543 MiB |
| CPU seconds, all threads | 138.7 | 21.6 |
| slowest transaction, milliseconds | 20.0 | 5.6 |

| steady | |
|---|---|
| records a second, elapsed | 23139 |
| records a second, in the engine | 23613 |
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
| time | 128.7 s |
| of that, counted by Linux as waiting for a disk | 3.8 s |
| CPU time, all threads | 164.1 s |
| `nvme2n1`: read, written | 1348, 15204 MiB |
| speed, both ways | 135 MB/s |
| requests | 1528 a second, 86 KiB each |
| busy | 8% of the time |
| queue depth while busy | 4.2 |
