xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-4000-a-1-before.csv rate=4000 records=240000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 231426 | 48.3 | 14.6 | 655.4 | 1179.6 | 6141.1 |
| begin | 231426 | 1.3 | 0.8 | 1.3 | 213.0 | 4150.4 |
| `get` that finds a value | 344344 | 7.0 | 2.0 | 122.9 | 401.4 | 3171.5 |
| `get` that finds none | 49267 | 3.3 | 2.6 | 23.6 | 94.2 | 714.4 |
| scan of a prefix | 76824 | 60.2 | 20.0 | 524.3 | 868.4 | 1482.0 |
| buffer the writes of a record | 240000 | 1.3 | 0.7 | 6.4 | 9.2 | 252.6 |
| commit | 231426 | 14.6 | 9.2 | 61.4 | 135.2 | 4808.7 |
| in it, `apply` of a record | 239993 | 13.2 | 8.4 | 54.3 | 208.9 | 3192.8 |
| in it, `apply` that ends a cycle | 7 | 256.0 | 245.8 | 368.1 | 368.1 | 368.1 |
| in it, `publish` | 7 | 3885.3 | 3801.1 | 4442.4 | 4442.4 | 4442.4 |
| record, from arrival to commit | 240000 | 137.7 | 71.7 | 1032.2 | 4980.7 | 10693.2 |

Slowest transactions, in milliseconds, and the second they ended at: 6.1 at 41.4, 5.5 at 7.5, 5.4 at 32.9, 5.2 at 49.8, 4.9 at 24.4, 4.7 at 41.4, 4.7 at 49.8, 4.6 at 16.0, 4.6 at 16.0, 4.6 at 24.4.

| | fill | steady |
|---|---|---|
| seconds | 126.6 | 60.0 |
| received, keys and values | 3973 MiB | 209 MiB |
| written, as the program asked | 13776 MiB | 1032 MiB |
| written, as Linux sent to the disk | 13802 MiB | 1034 MiB |
| read from the disk | 328 MiB | 373 MiB |
| CPU seconds, all threads | 157.2 | 18.2 |
| slowest transaction, milliseconds | 1195.0 | 6.1 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 21451 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.95 |
| files at the end | 255, 1015 MiB |
| memory at most | 270 MiB |
| calls of merge operators | 2793200 |
| read | 594008 found, 49267 missing, digest 7717e2f24439b960 |
| contents | 8151040 pairs, digest 83d445e5d4686f12 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 191.6 s |
| of that, counted by Linux as waiting for a disk | 4.5 s |
| CPU time, all threads | 179.9 s |
| `nvme2n1`: read, written | 1075, 15106 MiB |
| speed, both ways | 89 MB/s |
| requests | 948 a second, 91 KiB each |
| busy | 5% of the time |
| queue depth while busy | 4.6 |
