xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-fast-c-3-publish.csv files=0 records=1000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 31250 | 1669.6 | 1441.8 | 5505.0 | 8388.6 | 11534.9 |
| begin | 31250 | 2.6 | 1.3 | 2.6 | 376.8 | 4788.0 |
| `get` that finds a value | 1435531 | 6.5 | 1.6 | 63.5 | 417.8 | 3266.0 |
| `get` that finds none | 204479 | 3.6 | 2.4 | 25.1 | 311.3 | 904.5 |
| scan of a prefix | 320024 | 64.0 | 20.5 | 589.8 | 983.0 | 4404.1 |
| buffer the writes of a record | 1000000 | 1.8 | 0.9 | 8.7 | 19.5 | 178.8 |
| commit | 31250 | 632.5 | 368.6 | 4325.4 | 6946.8 | 9024.4 |
| in it, `apply` of a record | 999971 | 19.2 | 7.6 | 69.6 | 1507.3 | 7130.5 |
| in it, `apply` that ends a cycle | 29 | 295.7 | 233.5 | 762.2 | 762.2 | 762.2 |

Slowest transactions, in milliseconds, and the second they ended at: 11.5 at 20.9, 10.9 at 32.1, 10.9 at 12.4, 10.8 at 24.2, 10.3 at 28.0, 10.2 at 38.6, 10.0 at 26.3, 9.7 at 46.0, 9.6 at 0.2, 9.6 at 51.6.

| | fill | steady |
|---|---|---|
| seconds | 123.6 | 53.0 |
| received, keys and values | 3973 MiB | 870 MiB |
| written, as the program asked | 13414 MiB | 3759 MiB |
| written, as Linux sent to the disk | 13440 MiB | 3766 MiB |
| read from the disk | 420 MiB | 1633 MiB |
| CPU seconds, all threads | 161.9 | 64.7 |
| slowest transaction, milliseconds | 23.5 | 11.5 |

| steady | |
|---|---|
| records a second, elapsed | 18877 |
| records a second, in the engine | 19167 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.33 |
| files at the end | 275, 1102 MiB |
| memory at most | 284 MiB |
| calls of merge operators | 3320561 |
| read | 2475595 found, 204479 missing, digest 24cdfffa8cb05318 |
| contents | 8160731 pairs, digest 680fd2774ce5e6ee |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 181.9 s |
| of that, counted by Linux as waiting for a disk | 7.4 s |
| CPU time, all threads | 231.4 s |
| `nvme2n1`: read, written | 2464, 17520 MiB |
| speed, both ways | 115 MB/s |
| requests | 1479 a second, 76 KiB each |
| busy | 11% of the time |
| queue depth while busy | 2.9 |
