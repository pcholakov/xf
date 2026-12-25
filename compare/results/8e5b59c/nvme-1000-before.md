xf /mnt/nvme/xf-pauses/store retained=200000 timeline=results/nvme-1000-main.csv batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 98796 | 105.8 | 30.2 | 1179.6 | 2621.4 | 71303.7 |
| begin | 98796 | 2.7 | 3.5 | 4.0 | 6.1 | 42.6 |
| `get` that finds a value | 143465 | 13.6 | 5.2 | 204.8 | 458.8 | 873.5 |
| `get` that finds none | 20536 | 27.9 | 22.5 | 159.7 | 376.8 | 414.9 |
| scan of a prefix | 32020 | 110.0 | 38.9 | 704.5 | 999.4 | 1212.7 |
| buffer the writes of a record | 100000 | 2.1 | 1.5 | 6.4 | 10.5 | 245.5 |
| commit | 98796 | 39.7 | 15.4 | 237.6 | 1507.3 | 71292.2 |
| in it, `apply` of a record | 99997 | 36.1 | 14.6 | 229.4 | 737.3 | 23647.9 |
| in it, `apply` that ends a cycle | 3 | 59436.3 | 59768.8 | 60536.5 | 60536.5 | 60536.5 |
| in it, `publish` | 3 | 10873.9 | 11010.0 | 11621.0 | 11621.0 | 11621.0 |
| record, from arrival to commit | 100000 | 336.0 | 96.3 | 4325.4 | 44040.2 | 74906.0 |

Slowest transactions, in milliseconds, and the second they ended at: 71.3 at 61.8, 70.4 at 27.9, 69.3 at 95.7, 25.6 at 2.5, 23.7 at 66.0, 23.1 at 34.3, 21.2 at 99.6, 21.1 at 32.1, 20.2 at 36.3, 20.2 at 98.2.

| | fill | steady |
|---|---|---|
| seconds | 113.2 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 23168 MiB | 634 MiB |
| written, as Linux sent to the disk | 23175 MiB | 634 MiB |
| read from the disk | 2272 MiB | 636 MiB |
| CPU seconds, all threads | 105.3 | 8.7 |
| slowest transaction, milliseconds | 68.5 | 71.3 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 9571 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.29 |
| files at the end | 1715 MiB |
| memory at most | 297 MiB |
| calls of merge operators | 2672546 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 218.2 s |
| of that, counted by Linux as waiting for a disk | 8.5 s |
| CPU time, all threads | 117.9 s |
| `nvme2n1`: read, written | 4011, 23959 MiB |
| speed, both ways | 134 MB/s |
| requests | 1274 a second, 103 KiB each |
| busy | 5% of the time |
| queue depth while busy | 12.5 |
