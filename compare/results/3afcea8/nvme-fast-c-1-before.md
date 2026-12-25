xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-fast-c-1-before.csv records=1000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 31250 | 1675.3 | 1212.4 | 3997.7 | 12582.9 | 667109.9 |
| begin | 31250 | 2.1 | 1.1 | 2.4 | 344.1 | 1369.5 |
| `get` that finds a value | 1435531 | 5.9 | 1.6 | 44.0 | 401.4 | 3351.5 |
| `get` that finds none | 204479 | 3.5 | 2.4 | 25.1 | 294.9 | 915.3 |
| scan of a prefix | 320024 | 60.9 | 18.9 | 557.1 | 950.3 | 5618.7 |
| buffer the writes of a record | 1000000 | 1.8 | 0.9 | 8.4 | 18.9 | 109.1 |
| commit | 31250 | 698.3 | 335.9 | 901.1 | 10485.8 | 666790.3 |
| in it, `apply` of a record | 999971 | 21.3 | 7.0 | 45.1 | 221.2 | 666499.2 |
| in it, `apply` that ends a cycle | 29 | 270.9 | 217.1 | 700.4 | 700.4 | 700.4 |
| in it, `publish` | 29 | 3190.1 | 3211.3 | 4086.7 | 4086.7 | 4086.7 |

Slowest transactions, in milliseconds, and the second they ended at: 667.1 at 34.2, 642.7 at 23.7, 639.4 at 52.8, 514.9 at 41.6, 464.7 at 36.3, 406.7 at 47.1, 397.6 at 6.4, 384.7 at 45.3, 365.1 at 13.4, 363.2 at 28.9.

| | fill | steady |
|---|---|---|
| seconds | 126.2 | 53.1 |
| received, keys and values | 3973 MiB | 870 MiB |
| written, as the program asked | 13776 MiB | 3866 MiB |
| written, as Linux sent to the disk | 13802 MiB | 3873 MiB |
| read from the disk | 329 MiB | 1710 MiB |
| CPU seconds, all threads | 157.6 | 64.5 |
| slowest transaction, milliseconds | 1232.8 | 667.1 |

| steady | |
|---|---|
| records a second, elapsed | 18826 |
| records a second, in the engine | 19101 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.45 |
| files at the end | 280, 1135 MiB |
| memory at most | 283 MiB |
| calls of merge operators | 3320561 |
| read | 2475595 found, 204479 missing, digest 24cdfffa8cb05318 |
| contents | 8160731 pairs, digest 680fd2774ce5e6ee |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 184.5 s |
| of that, counted by Linux as waiting for a disk | 7.3 s |
| CPU time, all threads | 226.7 s |
| `nvme2n1`: read, written | 2445, 17997 MiB |
| speed, both ways | 116 MB/s |
| requests | 1454 a second, 78 KiB each |
| busy | 11% of the time |
| queue depth while busy | 3.2 |
