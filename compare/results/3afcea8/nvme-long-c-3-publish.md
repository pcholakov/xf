xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-long-c-3-publish.csv files=0 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 1663.1 | 1441.8 | 5505.0 | 8257.5 | 12868.2 |
| begin | 187500 | 2.5 | 1.3 | 2.6 | 360.4 | 3151.2 |
| `get` that finds a value | 8627690 | 6.1 | 1.6 | 47.1 | 401.4 | 3766.0 |
| `get` that finds none | 1212318 | 3.8 | 2.3 | 26.6 | 352.3 | 3040.3 |
| scan of a prefix | 1920032 | 67.1 | 19.5 | 639.0 | 999.4 | 5683.3 |
| buffer the writes of a record | 6000000 | 1.8 | 0.9 | 8.7 | 19.5 | 336.6 |
| commit | 187500 | 612.0 | 352.3 | 4325.4 | 7077.9 | 10020.8 |
| in it, `apply` of a record | 5999823 | 18.6 | 7.2 | 63.5 | 1540.1 | 6892.0 |
| in it, `apply` that ends a cycle | 177 | 298.1 | 241.7 | 704.5 | 732.6 | 732.6 |

Slowest transactions, in milliseconds, and the second they ended at: 12.9 at 0.2, 11.7 at 310.9, 11.7 at 278.7, 11.5 at 291.1, 11.5 at 150.8, 11.3 at 0.2, 11.1 at 51.7, 11.1 at 201.2, 11.1 at 0.0, 11.0 at 156.3.

| | fill | steady |
|---|---|---|
| seconds | 123.0 | 316.5 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13414 MiB | 22191 MiB |
| written, as Linux sent to the disk | 13440 MiB | 22233 MiB |
| read from the disk | 418 MiB | 11400 MiB |
| CPU seconds, all threads | 160.2 | 385.1 |
| slowest transaction, milliseconds | 22.7 | 12.9 |

| steady | |
|---|---|
| records a second, elapsed | 18956 |
| records a second, in the engine | 19241 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.26 |
| files at the end | 279, 1106 MiB |
| memory at most | 301 MiB |
| calls of merge operators | 6920696 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 445.1 s |
| of that, counted by Linux as waiting for a disk | 34.4 s |
| CPU time, all threads | 550.7 s |
| `nvme2n1`: read, written | 12283, 36384 MiB |
| speed, both ways | 115 MB/s |
| requests | 2009 a second, 56 KiB each |
| busy | 21% of the time |
| queue depth while busy | 1.9 |
