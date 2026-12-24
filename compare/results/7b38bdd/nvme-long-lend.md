xf /mnt/nvme/xf-pauses-e/store retained=200000 helper=1 batch=32 timeline=results/nvme-long-lend.csv records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 2141.0 | 1900.5 | 6160.4 | 11272.2 | 24446.8 |
| begin | 187500 | 1.7 | 1.1 | 2.0 | 112.6 | 5829.8 |
| `get` that finds a value | 8627690 | 9.0 | 1.5 | 159.7 | 450.6 | 7164.6 |
| `get` that finds none | 1212318 | 40.8 | 17.4 | 401.4 | 704.5 | 5661.1 |
| scan of a prefix | 1920032 | 104.5 | 33.8 | 819.2 | 1245.2 | 9593.8 |
| buffer the writes of a record | 6000000 | 1.6 | 0.8 | 7.9 | 16.9 | 300.5 |
| commit | 187500 | 337.9 | 294.9 | 753.7 | 6684.7 | 18447.5 |
| in it, `apply` of a record | 5999823 | 10.1 | 6.3 | 39.9 | 159.7 | 6783.0 |
| in it, `apply` that ends a cycle | 177 | 227.6 | 217.1 | 540.7 | 832.2 | 832.2 |
| in it, `publish` | 177 | 2970.9 | 3145.7 | 4128.8 | 4280.8 | 4280.8 |

Slowest transactions, in milliseconds, and the second they ended at: 24.4 at 155.2, 22.0 at 374.1, 19.8 at 8.6, 19.5 at 57.6, 18.9 at 321.3, 17.4 at 6.4, 17.2 at 184.9, 16.5 at 326.1, 16.4 at 388.7, 16.4 at 2.0.

| | fill | steady |
|---|---|---|
| seconds | 78.2 | 405.6 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 23288 MiB | 37753 MiB |
| written, as Linux sent to the disk | 23333 MiB | 37826 MiB |
| read from the disk | 2256 MiB | 46500 MiB |
| CPU seconds, all threads | 101.0 | 320.1 |
| slowest transaction, milliseconds | 593.1 | 24.4 |

| steady | |
|---|---|
| records a second, elapsed | 14794 |
| records a second, in the engine | 14946 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.25 |
| files at the end | 293, 1995 MiB |
| memory at most | 279 MiB |
| calls of merge operators | 6920564 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 489.9 s |
| of that, counted by Linux as waiting for a disk | 76.3 s |
| CPU time, all threads | 425.9 s |
| `nvme2n1`: read, written | 50024, 62173 MiB |
| speed, both ways | 240 MB/s |
| requests | 4963 a second, 47 KiB each |
| busy | 42% of the time |
| queue depth while busy | 2.1 |
