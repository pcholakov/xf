xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-long-c-5-files64.csv files=64 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 2733.5 | 2359.3 | 11010.0 | 14942.2 | 33698.5 |
| begin | 187500 | 2.4 | 1.4 | 2.4 | 335.9 | 3082.8 |
| `get` that finds a value | 8627690 | 10.2 | 1.6 | 43.0 | 950.3 | 8849.3 |
| `get` that finds none | 1212318 | 5.7 | 2.4 | 26.1 | 884.7 | 4256.8 |
| scan of a prefix | 1920032 | 148.2 | 22.0 | 1736.7 | 2752.5 | 14547.3 |
| buffer the writes of a record | 6000000 | 1.8 | 0.9 | 9.2 | 21.5 | 267.8 |
| commit | 187500 | 648.3 | 352.3 | 8912.9 | 12845.1 | 20398.2 |
| in it, `apply` of a record | 5999823 | 19.7 | 7.2 | 52.2 | 1671.2 | 16805.6 |
| in it, `apply` that ends a cycle | 177 | 414.0 | 241.7 | 1380.5 | 1380.5 | 1380.5 |

Slowest transactions, in milliseconds, and the second they ended at: 33.7 at 0.1, 29.0 at 0.6, 27.5 at 0.2, 27.5 at 0.2, 23.4 at 0.6, 22.5 at 0.1, 21.6 at 299.8, 21.3 at 392.7, 21.2 at 0.2, 21.2 at 75.6.

| | fill | steady |
|---|---|---|
| seconds | 169.4 | 517.4 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13414 MiB | 22195 MiB |
| written, as Linux sent to the disk | 13440 MiB | 22238 MiB |
| read from the disk | 406 MiB | 10188 MiB |
| CPU seconds, all threads | 158.3 | 390.2 |
| slowest transaction, milliseconds | 33.6 | 33.7 |

| steady | |
|---|---|
| records a second, elapsed | 11596 |
| records a second, in the engine | 11707 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.26 |
| files at the end | 279, 1106 MiB |
| memory at most | 302 MiB |
| calls of merge operators | 6920696 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 693.3 s |
| of that, counted by Linux as waiting for a disk | 184.3 s |
| CPU time, all threads | 553.8 s |
| `nvme1n1`: read, written | 11068, 36380 MiB |
| speed, both ways | 72 MB/s |
| requests | 972 a second, 72 KiB each |
| busy | 57% of the time |
| queue depth while busy | 2.2 |
