xf /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/paced-xf.csv helper=1 records=400000 batch=32 rate=4000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 393650 | 36.3 | 11.8 | 434.2 | 1081.3 | 5557.9 |
| begin | 393650 | 1.0 | 0.7 | 1.1 | 135.2 | 2648.4 |
| `get` that finds a value | 573967 | 5.0 | 1.6 | 43.0 | 294.9 | 2682.7 |
| `get` that finds none | 82025 | 2.5 | 2.0 | 17.9 | 98.3 | 484.6 |
| scan of a prefix | 127988 | 46.8 | 15.9 | 417.8 | 753.7 | 3768.0 |
| buffer the writes of a record | 400000 | 1.0 | 0.5 | 4.6 | 6.8 | 300.2 |
| commit | 393650 | 11.2 | 7.3 | 43.0 | 110.6 | 1886.6 |
| in it, `apply` of a record | 399989 | 10.4 | 6.8 | 38.9 | 167.9 | 1884.9 |
| in it, `apply` that ends a cycle | 11 | 205.0 | 188.4 | 287.3 | 287.3 | 287.3 |
| record, from arrival to commit | 400000 | 96.6 | 65.5 | 737.3 | 2490.4 | 8568.5 |

Slowest transactions, in milliseconds, and the second they ended at: 5.6 at 0.1, 4.1 at 24.0, 4.0 at 15.5, 3.9 at 0.1, 3.6 at 7.0, 3.4 at 0.0, 3.4 at 0.1, 3.3 at 0.5, 3.2 at 0.1, 3.0 at 0.1.

| | fill | steady |
|---|---|---|
| seconds | 105.8 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13414 MiB | 1487 MiB |
| written, as Linux sent to the disk | 13440 MiB | 1490 MiB |
| read from the disk | 422 MiB | 547 MiB |
| CPU seconds, all threads | 138.2 | 23.4 |
| slowest transaction, milliseconds | 18.9 | 5.6 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 27989 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.28 |
| files at the end | 264, 1062 MiB |
| memory at most | 273 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 209.8 s |
| of that, counted by Linux as waiting for a disk | 4.3 s |
| CPU time, all threads | 165.3 s |
| `nvme2n1`: read, written | 1348, 15205 MiB |
| speed, both ways | 83 MB/s |
| requests | 937 a second, 86 KiB each |
| busy | 4% of the time |
| queue depth while busy | 5.0 |
