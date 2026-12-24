xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-fast-c-5-files64.csv files=64 records=1000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 31250 | 1652.4 | 1441.8 | 5505.0 | 8126.5 | 14612.0 |
| begin | 31250 | 2.8 | 1.3 | 2.8 | 376.8 | 3291.7 |
| `get` that finds a value | 1435531 | 6.3 | 1.6 | 48.1 | 409.6 | 3363.5 |
| `get` that finds none | 204479 | 3.5 | 2.5 | 24.6 | 262.1 | 673.1 |
| scan of a prefix | 320024 | 64.6 | 21.0 | 589.8 | 950.3 | 4947.7 |
| buffer the writes of a record | 1000000 | 1.8 | 0.9 | 8.7 | 20.0 | 112.9 |
| commit | 31250 | 617.8 | 376.8 | 4128.8 | 6815.7 | 10742.4 |
| in it, `apply` of a record | 999971 | 18.8 | 7.8 | 67.6 | 1409.0 | 6475.9 |
| in it, `apply` that ends a cycle | 29 | 270.8 | 233.5 | 763.2 | 763.2 | 763.2 |

Slowest transactions, in milliseconds, and the second they ended at: 14.6 at 0.0, 12.9 at 8.8, 12.0 at 0.2, 11.4 at 17.4, 10.0 at 0.1, 9.6 at 26.1, 9.6 at 23.4, 9.5 at 21.0, 9.4 at 27.8, 9.4 at 0.5.

| | fill | steady |
|---|---|---|
| seconds | 122.5 | 52.5 |
| received, keys and values | 3973 MiB | 870 MiB |
| written, as the program asked | 13414 MiB | 3759 MiB |
| written, as Linux sent to the disk | 13440 MiB | 3766 MiB |
| read from the disk | 407 MiB | 1491 MiB |
| CPU seconds, all threads | 161.1 | 65.0 |
| slowest transaction, milliseconds | 23.1 | 14.6 |

| steady | |
|---|---|
| records a second, elapsed | 19063 |
| records a second, in the engine | 19365 |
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
| time | 179.7 s |
| of that, counted by Linux as waiting for a disk | 6.9 s |
| CPU time, all threads | 230.7 s |
| `nvme2n1`: read, written | 2311, 17520 MiB |
| speed, both ways | 116 MB/s |
| requests | 1421 a second, 80 KiB each |
| busy | 11% of the time |
| queue depth while busy | 2.9 |
