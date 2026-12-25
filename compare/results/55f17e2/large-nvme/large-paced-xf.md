xf /mnt/nvme/xf-v4/store retained=2000000 timeline=results/nvme/large-paced-xf.csv helper=1 batch=32 rate=1000 records=300000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 286898 | 195.8 | 33.8 | 2687.0 | 3407.9 | 8481.3 |
| begin | 286898 | 3.0 | 3.8 | 4.9 | 10.8 | 3257.8 |
| `get` that finds a value | 431992 | 33.6 | 4.5 | 393.2 | 573.4 | 1283.8 |
| `get` that finds none | 59988 | 10.6 | 5.6 | 188.4 | 409.6 | 718.2 |
| scan of a prefix | 95980 | 338.8 | 241.7 | 1409.0 | 1703.9 | 6068.4 |
| buffer the writes of a record | 300000 | 2.3 | 1.6 | 7.6 | 12.0 | 522.5 |
| commit | 286898 | 24.2 | 18.4 | 77.8 | 192.5 | 3704.2 |
| in it, `apply` of a record | 299991 | 21.8 | 16.4 | 71.7 | 172.0 | 3382.8 |
| in it, `apply` that ends a cycle | 9 | 1919.1 | 1835.0 | 2453.4 | 2453.4 | 2453.4 |
| record, from arrival to commit | 300000 | 368.5 | 104.4 | 3014.7 | 4718.6 | 11521.1 |

Slowest transactions, in milliseconds, and the second they ended at: 8.5 at 116.5, 8.2 at 150.4, 6.5 at 118.5, 6.4 at 82.6, 5.9 at 30.4, 5.7 at 296.7, 5.6 at 21.3, 5.5 at 116.4, 5.5 at 254.1, 5.5 at 116.5.

| | fill | steady |
|---|---|---|
| seconds | 1752.3 | 300.0 |
| received, keys and values | 39727 MiB | 261 MiB |
| written, as the program asked | 197777 MiB | 1465 MiB |
| written, as Linux sent to the disk | 198144 MiB | 1468 MiB |
| read from the disk | 74840 MiB | 3786 MiB |
| CPU seconds, all threads | 2151.3 | 40.8 |
| slowest transaction, milliseconds | 81.8 | 8.5 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 5341 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 5.63 |
| files at the end | 1997, 8148 MiB |
| memory at most | 639 MiB |
| calls of merge operators | 26234703 |
| read | 743920 found, 59988 missing, digest 8a549b715bccfb8e |
| contents | 78401714 pairs, digest 74fa6346769e3c2e |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 2103.7 s |
| of that, counted by Linux as waiting for a disk | 88.3 s |
| CPU time, all threads | 2236.0 s |
| `nvme2n1`: read, written | 86434, 203574 MiB |
| speed, both ways | 145 MB/s |
| requests | 1684 a second, 84 KiB each |
| busy | 13% of the time |
| queue depth while busy | 2.7 |
