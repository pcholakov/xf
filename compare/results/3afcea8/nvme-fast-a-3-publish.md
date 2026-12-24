xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-fast-a-3-publish.csv files=0 records=1000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 31250 | 1612.1 | 1376.3 | 5374.0 | 7995.4 | 10661.4 |
| begin | 31250 | 2.6 | 1.3 | 2.5 | 352.3 | 2950.6 |
| `get` that finds a value | 1435531 | 6.2 | 1.5 | 61.4 | 401.4 | 4308.2 |
| `get` that finds none | 204479 | 3.5 | 2.3 | 24.1 | 303.1 | 2862.0 |
| scan of a prefix | 320024 | 60.9 | 18.4 | 557.1 | 917.5 | 4464.2 |
| buffer the writes of a record | 1000000 | 1.8 | 0.9 | 8.4 | 19.5 | 103.3 |
| commit | 31250 | 623.5 | 352.3 | 4194.3 | 6946.8 | 8641.8 |
| in it, `apply` of a record | 999971 | 19.0 | 7.2 | 71.7 | 1507.3 | 6245.0 |
| in it, `apply` that ends a cycle | 29 | 274.3 | 217.1 | 747.0 | 747.0 | 747.0 |

Slowest transactions, in milliseconds, and the second they ended at: 10.7 at 25.2, 10.3 at 20.1, 10.2 at 0.2, 10.1 at 12.0, 9.7 at 26.9, 9.6 at 8.2, 9.4 at 37.2, 9.4 at 0.2, 9.1 at 7.3, 9.0 at 23.3.

| | fill | steady |
|---|---|---|
| seconds | 121.3 | 51.2 |
| received, keys and values | 3973 MiB | 870 MiB |
| written, as the program asked | 13414 MiB | 3759 MiB |
| written, as Linux sent to the disk | 13440 MiB | 3766 MiB |
| read from the disk | 421 MiB | 1641 MiB |
| CPU seconds, all threads | 158.6 | 62.9 |
| slowest transaction, milliseconds | 21.7 | 10.7 |

| steady | |
|---|---|
| records a second, elapsed | 19549 |
| records a second, in the engine | 19850 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.33 |
| files at the end | 275, 1102 MiB |
| memory at most | 282 MiB |
| calls of merge operators | 3320561 |
| read | 2475595 found, 204479 missing, digest 24cdfffa8cb05318 |
| contents | 8160731 pairs, digest 680fd2774ce5e6ee |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 177.7 s |
| of that, counted by Linux as waiting for a disk | 6.7 s |
| CPU time, all threads | 226.3 s |
| `nvme2n1`: read, written | 2473, 17520 MiB |
| speed, both ways | 118 MB/s |
| requests | 1515 a second, 76 KiB each |
| busy | 11% of the time |
| queue depth while busy | 3.0 |
