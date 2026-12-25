xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-fast-a-5-files64.csv files=64 records=1000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 31250 | 1599.1 | 1376.3 | 5242.9 | 7864.3 | 10983.0 |
| begin | 31250 | 2.5 | 1.3 | 2.9 | 385.0 | 1061.9 |
| `get` that finds a value | 1435531 | 6.1 | 1.6 | 49.2 | 401.4 | 3417.7 |
| `get` that finds none | 204479 | 3.4 | 2.4 | 23.6 | 254.0 | 1125.4 |
| scan of a prefix | 320024 | 61.5 | 19.5 | 557.1 | 917.5 | 4883.6 |
| buffer the writes of a record | 1000000 | 1.8 | 0.9 | 8.7 | 19.5 | 57.2 |
| commit | 31250 | 607.3 | 360.4 | 4063.2 | 6684.7 | 8978.4 |
| in it, `apply` of a record | 999971 | 18.5 | 7.4 | 65.5 | 1441.8 | 6775.9 |
| in it, `apply` that ends a cycle | 29 | 253.6 | 221.2 | 677.8 | 677.8 | 677.8 |

Slowest transactions, in milliseconds, and the second they ended at: 11.0 at 16.6, 10.9 at 0.0, 9.7 at 25.1, 9.6 at 26.8, 9.4 at 22.3, 9.3 at 30.7, 9.2 at 7.3, 9.0 at 8.2, 8.8 at 3.4, 8.6 at 0.1.

| | fill | steady |
|---|---|---|
| seconds | 119.2 | 50.8 |
| received, keys and values | 3973 MiB | 870 MiB |
| written, as the program asked | 13414 MiB | 3759 MiB |
| written, as Linux sent to the disk | 13440 MiB | 3766 MiB |
| read from the disk | 407 MiB | 1496 MiB |
| CPU seconds, all threads | 156.7 | 63.2 |
| slowest transaction, milliseconds | 21.9 | 11.0 |

| steady | |
|---|---|
| records a second, elapsed | 19699 |
| records a second, in the engine | 20012 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.33 |
| files at the end | 275, 1102 MiB |
| memory at most | 281 MiB |
| calls of merge operators | 3320561 |
| read | 2475595 found, 204479 missing, digest 24cdfffa8cb05318 |
| contents | 8160731 pairs, digest 680fd2774ce5e6ee |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 174.7 s |
| of that, counted by Linux as waiting for a disk | 6.6 s |
| CPU time, all threads | 224.4 s |
| `nvme2n1`: read, written | 2321, 17520 MiB |
| speed, both ways | 119 MB/s |
| requests | 1463 a second, 80 KiB each |
| busy | 10% of the time |
| queue depth while busy | 3.1 |
