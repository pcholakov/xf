xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-fast-b-3-publish.csv files=0 records=1000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 31250 | 1728.3 | 1507.3 | 5898.2 | 8912.9 | 14962.4 |
| begin | 31250 | 3.0 | 1.4 | 3.3 | 393.2 | 3395.6 |
| `get` that finds a value | 1435531 | 6.8 | 1.7 | 59.4 | 417.8 | 4442.1 |
| `get` that finds none | 204479 | 3.9 | 2.6 | 25.6 | 335.9 | 3309.0 |
| scan of a prefix | 320024 | 67.2 | 21.5 | 622.6 | 999.4 | 5549.9 |
| buffer the writes of a record | 1000000 | 1.8 | 0.9 | 8.7 | 20.5 | 149.6 |
| commit | 31250 | 643.2 | 385.0 | 4456.4 | 7340.0 | 9461.4 |
| in it, `apply` of a record | 999971 | 19.6 | 7.9 | 69.6 | 1507.3 | 6943.3 |
| in it, `apply` that ends a cycle | 29 | 305.6 | 233.5 | 649.8 | 649.8 | 649.8 |

Slowest transactions, in milliseconds, and the second they ended at: 15.0 at 0.0, 12.6 at 25.0, 11.8 at 0.1, 11.3 at 21.7, 11.1 at 12.9, 10.6 at 27.1, 10.5 at 49.7, 10.5 at 9.1, 10.3 at 41.8, 10.1 at 24.1.

| | fill | steady |
|---|---|---|
| seconds | 124.6 | 54.8 |
| received, keys and values | 3973 MiB | 870 MiB |
| written, as the program asked | 13414 MiB | 3759 MiB |
| written, as Linux sent to the disk | 13440 MiB | 3766 MiB |
| read from the disk | 421 MiB | 1632 MiB |
| CPU seconds, all threads | 162.7 | 66.7 |
| slowest transaction, milliseconds | 24.5 | 15.0 |

| steady | |
|---|---|
| records a second, elapsed | 18239 |
| records a second, in the engine | 18516 |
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
| time | 184.9 s |
| of that, counted by Linux as waiting for a disk | 7.9 s |
| CPU time, all threads | 234.3 s |
| `nvme2n1`: read, written | 2462, 17521 MiB |
| speed, both ways | 113 MB/s |
| requests | 1452 a second, 76 KiB each |
| busy | 11% of the time |
| queue depth while busy | 2.8 |
