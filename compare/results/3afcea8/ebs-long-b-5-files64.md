xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-long-b-5-files64.csv files=64 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 2810.5 | 2424.8 | 11010.0 | 14942.2 | 36867.6 |
| begin | 187500 | 2.5 | 1.4 | 2.6 | 376.8 | 3389.9 |
| `get` that finds a value | 8627690 | 10.6 | 1.7 | 46.1 | 966.7 | 5062.0 |
| `get` that finds none | 1212318 | 6.0 | 2.7 | 27.6 | 884.7 | 6075.7 |
| scan of a prefix | 1920032 | 151.2 | 24.1 | 1736.7 | 2818.0 | 12193.0 |
| buffer the writes of a record | 6000000 | 1.9 | 0.9 | 9.5 | 21.5 | 997.1 |
| commit | 187500 | 671.8 | 393.2 | 8650.8 | 12845.1 | 22073.2 |
| in it, `apply` of a record | 5999823 | 20.4 | 8.1 | 58.4 | 1605.6 | 16927.8 |
| in it, `apply` that ends a cycle | 177 | 423.6 | 258.0 | 1409.0 | 1453.9 | 1453.9 |

Slowest transactions, in milliseconds, and the second they ended at: 36.9 at 0.1, 31.1 at 0.2, 30.2 at 0.3, 27.9 at 0.7, 27.7 at 0.6, 27.1 at 1.0, 24.0 at 308.9, 23.1 at 0.2, 22.9 at 1.4, 22.3 at 0.1.

| | fill | steady |
|---|---|---|
| seconds | 172.5 | 532.2 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13414 MiB | 22195 MiB |
| written, as Linux sent to the disk | 13440 MiB | 22238 MiB |
| read from the disk | 407 MiB | 10222 MiB |
| CPU seconds, all threads | 163.3 | 410.7 |
| slowest transaction, milliseconds | 34.0 | 36.9 |

| steady | |
|---|---|
| records a second, elapsed | 11273 |
| records a second, in the engine | 11386 |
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
| time | 711.4 s |
| of that, counted by Linux as waiting for a disk | 187.1 s |
| CPU time, all threads | 579.5 s |
| `nvme1n1`: read, written | 11105, 36388 MiB |
| speed, both ways | 70 MB/s |
| requests | 949 a second, 72 KiB each |
| busy | 55% of the time |
| queue depth while busy | 2.2 |
