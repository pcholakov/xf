xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-fast-b-1-before.csv records=1000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 31250 | 1719.0 | 1245.2 | 4128.8 | 12582.9 | 656799.0 |
| begin | 31250 | 2.4 | 1.1 | 2.8 | 401.4 | 1350.8 |
| `get` that finds a value | 1435531 | 6.0 | 1.6 | 43.0 | 409.6 | 3536.0 |
| `get` that finds none | 204479 | 3.6 | 2.4 | 25.6 | 319.5 | 1350.7 |
| scan of a prefix | 320024 | 63.3 | 18.9 | 589.8 | 999.4 | 4859.6 |
| buffer the writes of a record | 1000000 | 1.8 | 0.9 | 8.4 | 19.5 | 177.7 |
| commit | 31250 | 712.4 | 344.1 | 917.5 | 11272.2 | 656175.1 |
| in it, `apply` of a record | 999971 | 21.7 | 7.2 | 46.1 | 225.3 | 655744.5 |
| in it, `apply` that ends a cycle | 29 | 297.9 | 233.5 | 1224.6 | 1224.6 | 1224.6 |
| in it, `publish` | 29 | 3315.4 | 3276.8 | 4074.3 | 4074.3 | 4074.3 |

Slowest transactions, in milliseconds, and the second they ended at: 656.8 at 24.3, 652.8 at 35.0, 599.1 at 54.2, 550.5 at 42.5, 507.4 at 37.1, 435.8 at 6.5, 418.6 at 48.3, 417.5 at 13.6, 417.3 at 46.3, 385.1 at 29.4.

| | fill | steady |
|---|---|---|
| seconds | 126.7 | 54.5 |
| received, keys and values | 3973 MiB | 870 MiB |
| written, as the program asked | 13776 MiB | 3866 MiB |
| written, as Linux sent to the disk | 13802 MiB | 3873 MiB |
| read from the disk | 328 MiB | 1669 MiB |
| CPU seconds, all threads | 157.1 | 65.4 |
| slowest transaction, milliseconds | 1253.4 | 656.8 |

| steady | |
|---|---|
| records a second, elapsed | 18353 |
| records a second, in the engine | 18616 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.45 |
| files at the end | 280, 1135 MiB |
| memory at most | 279 MiB |
| calls of merge operators | 3320561 |
| read | 2475595 found, 204479 missing, digest 24cdfffa8cb05318 |
| contents | 8160731 pairs, digest 680fd2774ce5e6ee |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 186.4 s |
| of that, counted by Linux as waiting for a disk | 8.1 s |
| CPU time, all threads | 227.1 s |
| `nvme2n1`: read, written | 2402, 17997 MiB |
| speed, both ways | 115 MB/s |
| requests | 1429 a second, 78 KiB each |
| busy | 11% of the time |
| queue depth while busy | 3.1 |
