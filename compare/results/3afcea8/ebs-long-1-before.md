xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-long-1-before.csv records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 3092.3 | 2359.3 | 9175.0 | 28311.6 | 1133257.9 |
| begin | 187500 | 2.2 | 1.4 | 2.3 | 344.1 | 3386.9 |
| `get` that finds a value | 8627690 | 11.8 | 1.7 | 53.2 | 983.0 | 16548.3 |
| `get` that finds none | 1212318 | 6.7 | 2.7 | 28.7 | 917.5 | 4226.1 |
| scan of a prefix | 1920032 | 160.1 | 23.0 | 1835.0 | 2949.1 | 8574.0 |
| buffer the writes of a record | 6000000 | 1.9 | 0.9 | 9.5 | 21.5 | 326.9 |
| commit | 187500 | 803.3 | 360.4 | 966.7 | 24641.5 | 1132959.2 |
| in it, `apply` of a record | 5999823 | 24.1 | 7.7 | 49.2 | 217.1 | 1132664.7 |
| in it, `apply` that ends a cycle | 177 | 505.9 | 249.9 | 1540.1 | 1660.8 | 1660.8 |
| in it, `publish` | 177 | 17639.3 | 17825.8 | 19398.7 | 19600.2 | 19600.2 |

Slowest transactions, in milliseconds, and the second they ended at: 1133.3 at 57.0, 1083.5 at 233.1, 981.8 at 452.4, 952.6 at 411.7, 951.6 at 193.4, 945.0 at 553.9, 873.2 at 461.9, 825.5 at 91.4, 824.7 at 39.5, 819.3 at 124.4.

| | fill | steady |
|---|---|---|
| seconds | 176.4 | 584.9 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13773 MiB | 22891 MiB |
| written, as Linux sent to the disk | 13799 MiB | 22935 MiB |
| read from the disk | 325 MiB | 12355 MiB |
| CPU seconds, all threads | 157.3 | 420.2 |
| slowest transaction, milliseconds | 1918.1 | 1133.3 |

| steady | |
|---|---|
| records a second, elapsed | 10258 |
| records a second, in the engine | 10348 |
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
| time | 769.5 s |
| of that, counted by Linux as waiting for a disk | 218.2 s |
| CPU time, all threads | 583.0 s |
| `nvme1n1`: read, written | 13115, 37482 MiB |
| speed, both ways | 69 MB/s |
| requests | 1013 a second, 66 KiB each |
| busy | 56% of the time |
| queue depth while busy | 2.2 |
