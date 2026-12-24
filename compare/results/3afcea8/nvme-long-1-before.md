xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-long-1-before.csv records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 1694.9 | 1245.2 | 4128.8 | 11534.3 | 751049.6 |
| begin | 187500 | 2.3 | 1.1 | 2.2 | 360.4 | 3438.7 |
| `get` that finds a value | 8627690 | 5.9 | 1.5 | 47.1 | 393.2 | 3706.8 |
| `get` that finds none | 1212318 | 3.7 | 2.3 | 26.1 | 327.7 | 2734.7 |
| scan of a prefix | 1920032 | 63.7 | 18.4 | 589.8 | 999.4 | 5137.7 |
| buffer the writes of a record | 6000000 | 1.7 | 0.9 | 8.4 | 18.4 | 301.6 |
| commit | 187500 | 688.4 | 327.7 | 868.4 | 10223.6 | 750876.7 |
| in it, `apply` of a record | 5999823 | 21.0 | 6.8 | 44.0 | 213.0 | 750540.1 |
| in it, `apply` that ends a cycle | 177 | 302.4 | 241.7 | 737.3 | 745.0 | 745.0 |
| in it, `publish` | 177 | 3129.9 | 3342.3 | 4194.3 | 4645.0 | 4645.0 |

Slowest transactions, in milliseconds, and the second they ended at: 751.0 at 132.6, 742.2 at 306.7, 738.7 at 230.1, 669.3 at 196.9, 659.9 at 23.2, 653.4 at 33.6, 639.5 at 188.8, 636.8 at 110.1, 611.9 at 251.7, 590.8 at 52.4.

| | fill | steady |
|---|---|---|
| seconds | 124.8 | 322.3 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13776 MiB | 22878 MiB |
| written, as Linux sent to the disk | 13802 MiB | 22922 MiB |
| read from the disk | 336 MiB | 12159 MiB |
| CPU seconds, all threads | 155.8 | 386.6 |
| slowest transaction, milliseconds | 1225.5 | 751.0 |

| steady | |
|---|---|
| records a second, elapsed | 18617 |
| records a second, in the engine | 18880 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.39 |
| files at the end | 287, 1133 MiB |
| memory at most | 297 MiB |
| calls of merge operators | 6920564 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 452.6 s |
| of that, counted by Linux as waiting for a disk | 33.3 s |
| CPU time, all threads | 547.8 s |
| `nvme2n1`: read, written | 12932, 37480 MiB |
| speed, both ways | 117 MB/s |
| requests | 2031 a second, 56 KiB each |
| busy | 20% of the time |
| queue depth while busy | 2.0 |
