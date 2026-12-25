xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-fast-b-5-files64.csv files=64 records=1000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 31250 | 1660.2 | 1441.8 | 5505.0 | 8257.5 | 14281.3 |
| begin | 31250 | 2.6 | 1.3 | 3.3 | 376.8 | 1498.3 |
| `get` that finds a value | 1435531 | 6.3 | 1.7 | 50.2 | 409.6 | 4535.2 |
| `get` that finds none | 204479 | 3.6 | 2.5 | 24.6 | 278.5 | 3265.5 |
| scan of a prefix | 320024 | 64.3 | 21.0 | 589.8 | 950.3 | 4607.5 |
| buffer the writes of a record | 1000000 | 1.8 | 0.9 | 8.7 | 19.5 | 130.4 |
| commit | 31250 | 627.2 | 385.0 | 4128.8 | 6684.7 | 8790.5 |
| in it, `apply` of a record | 999971 | 19.1 | 7.8 | 69.6 | 1441.8 | 6132.7 |
| in it, `apply` that ends a cycle | 29 | 279.4 | 233.5 | 786.7 | 786.7 | 786.7 |

Slowest transactions, in milliseconds, and the second they ended at: 14.3 at 0.0, 13.3 at 0.1, 11.5 at 0.1, 11.1 at 0.1, 10.8 at 27.8, 10.6 at 45.8, 9.8 at 7.8, 9.7 at 47.9, 9.7 at 12.6, 9.3 at 31.9.

| | fill | steady |
|---|---|---|
| seconds | 123.7 | 52.7 |
| received, keys and values | 3973 MiB | 870 MiB |
| written, as the program asked | 13414 MiB | 3759 MiB |
| written, as Linux sent to the disk | 13440 MiB | 3766 MiB |
| read from the disk | 410 MiB | 1498 MiB |
| CPU seconds, all threads | 162.0 | 65.5 |
| slowest transaction, milliseconds | 22.4 | 14.3 |

| steady | |
|---|---|
| records a second, elapsed | 18981 |
| records a second, in the engine | 19275 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.33 |
| files at the end | 275, 1102 MiB |
| memory at most | 280 MiB |
| calls of merge operators | 3320561 |
| read | 2475595 found, 204479 missing, digest 24cdfffa8cb05318 |
| contents | 8160731 pairs, digest 680fd2774ce5e6ee |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 181.1 s |
| of that, counted by Linux as waiting for a disk | 6.5 s |
| CPU time, all threads | 232.1 s |
| `nvme2n1`: read, written | 2322, 17520 MiB |
| speed, both ways | 115 MB/s |
| requests | 1413 a second, 79 KiB each |
| busy | 10% of the time |
| queue depth while busy | 3.0 |
