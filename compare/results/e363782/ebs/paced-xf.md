xf /mnt/ebs/xf-compare/store retained=200000 timeline=results-after/ebs/paced-xf.csv records=400000 batch=32 rate=4000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 95313 | 875.1 | 15.1 | 13107.2 | 30408.7 | 103605.9 |
| begin | 95313 | 1.3 | 0.8 | 7.2 | 17.4 | 274.0 |
| `get` that finds a value | 573967 | 18.7 | 2.0 | 786.4 | 1081.3 | 3398.5 |
| `get` that finds none | 82025 | 48.9 | 17.4 | 950.3 | 1310.7 | 3311.6 |
| scan of a prefix | 127988 | 370.8 | 43.0 | 2621.4 | 3604.5 | 6915.1 |
| buffer the writes of a record | 400000 | 1.9 | 0.9 | 9.0 | 20.5 | 349.5 |
| commit | 95313 | 213.6 | 8.1 | 5242.9 | 24641.5 | 103545.5 |
| in it, `apply` of a record | 399989 | 47.6 | 8.7 | 901.1 | 1867.8 | 43088.3 |
| in it, `apply` that ends a cycle | 11 | 76893.5 | 77594.6 | 79205.5 | 79205.5 | 79205.5 |
| in it, `publish` | 11 | 24365.3 | 24641.5 | 26431.2 | 26431.2 | 26431.2 |
| record, from arrival to commit | 400000 | 197552.2 | 77594.6 | 1006633.0 | 1102264.9 | 1102264.9 |

Slowest transactions, in milliseconds, and the second they ended at: 103.6 at 40.9, 103.6 at 32.5, 103.4 at 49.4, 103.4 at 83.3, 103.3 at 7.1, 102.1 at 15.5, 101.5 at 57.9, 101.5 at 74.8, 101.0 at 24.0, 100.0 at 66.3.

| | fill | steady |
|---|---|---|
| seconds | 168.7 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23587 MiB | 2276 MiB |
| written, as Linux sent to the disk | 23594 MiB | 2276 MiB |
| read from the disk | 2823 MiB | 2138 MiB |
| CPU seconds, all threads | 120.5 | 26.3 |
| slowest transaction, milliseconds | 96.5 | 103.6 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 4796 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.54 |
| files at the end | 1765 MiB |
| memory at most | 292 MiB |
| calls of merge operators | 4996563 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 280.7 s |
| of that, counted by Linux as waiting for a disk | 79.5 s |
| CPU time, all threads | 151.4 s |
| `nvme1n1`: read, written | 6072, 26031 MiB |
| speed, both ways | 120 MB/s |
| requests | 929 a second, 126 KiB each |
| busy | 40% of the time |
| queue depth while busy | 4.1 |
