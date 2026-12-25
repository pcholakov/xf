xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-long-5-files64.csv files=64 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 2805.6 | 2424.8 | 11010.0 | 14942.2 | 38033.3 |
| begin | 187500 | 2.4 | 1.4 | 2.6 | 352.3 | 4425.5 |
| `get` that finds a value | 8627690 | 10.5 | 1.7 | 45.1 | 950.3 | 6537.0 |
| `get` that finds none | 1212318 | 5.9 | 2.7 | 27.1 | 884.7 | 4611.7 |
| scan of a prefix | 1920032 | 152.0 | 23.6 | 1769.5 | 2818.0 | 11673.7 |
| buffer the writes of a record | 6000000 | 1.8 | 0.9 | 9.2 | 21.5 | 283.4 |
| commit | 187500 | 665.0 | 385.0 | 8650.8 | 12845.1 | 24786.7 |
| in it, `apply` of a record | 5999823 | 20.2 | 7.9 | 57.3 | 1572.9 | 21899.4 |
| in it, `apply` that ends a cycle | 177 | 442.5 | 249.9 | 2097.2 | 2587.5 | 2587.5 |

Slowest transactions, in milliseconds, and the second they ended at: 38.0 at 0.1, 32.6 at 0.3, 30.2 at 0.6, 29.9 at 0.2, 27.8 at 0.7, 26.3 at 56.5, 26.2 at 0.2, 25.8 at 0.1, 24.6 at 50.0, 23.3 at 307.6.

| | fill | steady |
|---|---|---|
| seconds | 169.6 | 531.3 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13414 MiB | 22199 MiB |
| written, as Linux sent to the disk | 13440 MiB | 22241 MiB |
| read from the disk | 407 MiB | 10192 MiB |
| CPU seconds, all threads | 159.0 | 406.3 |
| slowest transaction, milliseconds | 33.4 | 38.0 |

| steady | |
|---|---|
| records a second, elapsed | 11294 |
| records a second, in the engine | 11406 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.26 |
| files at the end | 279, 1106 MiB |
| memory at most | 300 MiB |
| calls of merge operators | 6920696 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 707.6 s |
| of that, counted by Linux as waiting for a disk | 186.6 s |
| CPU time, all threads | 570.6 s |
| `nvme1n1`: read, written | 11075, 36388 MiB |
| speed, both ways | 70 MB/s |
| requests | 954 a second, 72 KiB each |
| busy | 55% of the time |
| queue depth while busy | 2.2 |
