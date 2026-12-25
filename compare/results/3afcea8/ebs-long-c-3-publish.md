xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-long-c-3-publish.csv files=0 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 2972.0 | 2555.9 | 11796.5 | 16515.1 | 37250.1 |
| begin | 187500 | 2.3 | 1.4 | 2.3 | 335.9 | 3015.6 |
| `get` that finds a value | 8627690 | 11.4 | 1.6 | 50.2 | 983.0 | 6940.1 |
| `get` that finds none | 1212318 | 6.2 | 2.5 | 27.1 | 901.1 | 4811.0 |
| scan of a prefix | 1920032 | 157.3 | 22.0 | 1835.0 | 2949.1 | 9333.5 |
| buffer the writes of a record | 6000000 | 1.8 | 0.9 | 9.2 | 22.0 | 493.2 |
| commit | 187500 | 734.3 | 360.4 | 9437.2 | 14417.9 | 26063.9 |
| in it, `apply` of a record | 5999823 | 22.4 | 7.3 | 56.3 | 2752.5 | 21124.2 |
| in it, `apply` that ends a cycle | 177 | 492.6 | 241.7 | 2097.2 | 3160.2 | 3160.2 |

Slowest transactions, in milliseconds, and the second they ended at: 37.3 at 0.1, 32.6 at 0.2, 32.2 at 0.7, 32.0 at 0.3, 29.2 at 0.7, 27.7 at 0.2, 27.5 at 325.5, 26.2 at 1.0, 25.4 at 0.2, 25.0 at 325.7.

| | fill | steady |
|---|---|---|
| seconds | 173.5 | 562.2 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13414 MiB | 22195 MiB |
| written, as Linux sent to the disk | 13440 MiB | 22238 MiB |
| read from the disk | 418 MiB | 11463 MiB |
| CPU seconds, all threads | 161.8 | 400.3 |
| slowest transaction, milliseconds | 34.7 | 37.3 |

| steady | |
|---|---|
| records a second, elapsed | 10673 |
| records a second, in the engine | 10767 |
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
| time | 743.9 s |
| of that, counted by Linux as waiting for a disk | 204.7 s |
| CPU time, all threads | 567.6 s |
| `nvme1n1`: read, written | 12349, 36389 MiB |
| speed, both ways | 69 MB/s |
| requests | 1015 a second, 66 KiB each |
| busy | 57% of the time |
| queue depth while busy | 2.2 |
