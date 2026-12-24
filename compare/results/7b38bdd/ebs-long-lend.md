xf /mnt/ebs/xf-pauses-e/store retained=200000 helper=1 batch=32 timeline=results/ebs-long-lend.csv records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 6493.7 | 5767.2 | 19922.9 | 29884.4 | 217772.3 |
| begin | 187500 | 1.8 | 1.3 | 2.0 | 21.0 | 5187.9 |
| `get` that finds a value | 8627690 | 26.8 | 1.6 | 901.1 | 1703.9 | 7609.9 |
| `get` that finds none | 1212318 | 135.5 | 20.0 | 1572.9 | 2162.7 | 6877.8 |
| scan of a prefix | 1920032 | 385.2 | 39.9 | 2883.6 | 3866.6 | 12451.6 |
| buffer the writes of a record | 6000000 | 1.8 | 0.9 | 8.7 | 21.0 | 349.4 |
| commit | 187500 | 380.7 | 319.5 | 770.0 | 19922.9 | 216481.7 |
| in it, `apply` of a record | 5999823 | 10.9 | 6.7 | 42.0 | 167.9 | 216071.5 |
| in it, `apply` that ends a cycle | 177 | 300.3 | 229.4 | 1409.0 | 1603.5 | 1603.5 |
| in it, `publish` | 177 | 17950.2 | 18350.1 | 19846.0 | 19846.0 | 19846.0 |

Slowest transactions, in milliseconds, and the second they ended at: 217.8 at 138.3, 138.8 at 468.4, 54.9 at 304.4, 53.8 at 1009.3, 52.9 at 77.8, 51.2 at 24.5, 49.7 at 81.8, 49.6 at 343.9, 47.7 at 12.2, 47.7 at 1067.9.

| | fill | steady |
|---|---|---|
| seconds | 166.2 | 1222.0 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 23271 MiB | 37744 MiB |
| written, as Linux sent to the disk | 23316 MiB | 37818 MiB |
| read from the disk | 2243 MiB | 45954 MiB |
| CPU seconds, all threads | 102.7 | 381.2 |
| slowest transaction, milliseconds | 2349.5 | 217.8 |

| steady | |
|---|---|
| records a second, elapsed | 4910 |
| records a second, in the engine | 4928 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.25 |
| files at the end | 287, 1955 MiB |
| memory at most | 277 MiB |
| calls of merge operators | 6920564 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 1401.8 s |
| of that, counted by Linux as waiting for a disk | 631.1 s |
| CPU time, all threads | 489.1 s |
| `nvme1n1`: read, written | 49440, 62193 MiB |
| speed, both ways | 84 MB/s |
| requests | 1547 a second, 53 KiB each |
| busy | 77% of the time |
| queue depth while busy | 2.1 |
