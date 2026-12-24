xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-fast-a-1-before.csv records=1000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 31250 | 1557.7 | 1114.1 | 3735.6 | 12845.1 | 703434.8 |
| begin | 31250 | 2.2 | 1.0 | 2.2 | 335.9 | 2662.2 |
| `get` that finds a value | 1435531 | 5.3 | 1.4 | 41.0 | 360.4 | 5677.1 |
| `get` that finds none | 204479 | 3.2 | 2.1 | 23.0 | 262.1 | 871.0 |
| scan of a prefix | 320024 | 56.1 | 16.9 | 516.1 | 901.1 | 6694.0 |
| buffer the writes of a record | 1000000 | 1.6 | 0.8 | 7.8 | 17.9 | 132.5 |
| commit | 31250 | 663.5 | 303.1 | 917.5 | 10223.6 | 703146.6 |
| in it, `apply` of a record | 999971 | 20.2 | 6.5 | 43.0 | 200.7 | 702805.4 |
| in it, `apply` that ends a cycle | 29 | 274.5 | 204.8 | 625.7 | 625.7 | 625.7 |
| in it, `publish` | 29 | 2874.9 | 2883.6 | 4122.9 | 4122.9 | 4122.9 |

Slowest transactions, in milliseconds, and the second they ended at: 703.4 at 30.6, 613.5 at 49.1, 539.8 at 20.6, 539.3 at 38.0, 501.1 at 41.5, 442.6 at 43.4, 414.5 at 32.9, 394.5 at 47.1, 391.4 at 5.6, 360.7 at 11.6.

| | fill | steady |
|---|---|---|
| seconds | 120.9 | 49.4 |
| received, keys and values | 3973 MiB | 870 MiB |
| written, as the program asked | 13776 MiB | 3866 MiB |
| written, as Linux sent to the disk | 13802 MiB | 3873 MiB |
| read from the disk | 332 MiB | 1694 MiB |
| CPU seconds, all threads | 150.6 | 59.7 |
| slowest transaction, milliseconds | 1068.1 | 703.4 |

| steady | |
|---|---|
| records a second, elapsed | 20252 |
| records a second, in the engine | 20543 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.45 |
| files at the end | 280, 1135 MiB |
| memory at most | 282 MiB |
| calls of merge operators | 3320561 |
| read | 2475595 found, 204479 missing, digest 24cdfffa8cb05318 |
| contents | 8160731 pairs, digest 680fd2774ce5e6ee |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 175.4 s |
| of that, counted by Linux as waiting for a disk | 7.2 s |
| CPU time, all threads | 214.9 s |
| `nvme2n1`: read, written | 2434, 17997 MiB |
| speed, both ways | 122 MB/s |
| requests | 1527 a second, 78 KiB each |
| busy | 11% of the time |
| queue depth while busy | 3.2 |
