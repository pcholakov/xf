xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-long-b-5-files64.csv files=64 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 1662.7 | 1441.8 | 5374.0 | 7995.4 | 12296.2 |
| begin | 187500 | 2.6 | 1.3 | 2.5 | 368.6 | 3332.1 |
| `get` that finds a value | 8627690 | 6.1 | 1.6 | 44.0 | 409.6 | 4130.0 |
| `get` that finds none | 1212318 | 3.9 | 2.5 | 26.1 | 360.4 | 3319.0 |
| scan of a prefix | 1920032 | 69.1 | 21.5 | 639.0 | 1015.8 | 5566.4 |
| buffer the writes of a record | 6000000 | 1.8 | 0.9 | 8.7 | 19.5 | 481.2 |
| commit | 187500 | 588.4 | 376.8 | 4063.2 | 6553.6 | 9136.5 |
| in it, `apply` of a record | 5999823 | 17.9 | 7.7 | 62.5 | 1376.3 | 7006.0 |
| in it, `apply` that ends a cycle | 177 | 290.9 | 241.7 | 737.3 | 816.9 | 816.9 |

Slowest transactions, in milliseconds, and the second they ended at: 12.3 at 0.1, 12.2 at 278.7, 11.2 at 0.0, 11.2 at 0.1, 10.6 at 143.9, 10.5 at 206.0, 10.4 at 143.8, 10.4 at 0.4, 10.3 at 202.5, 10.3 at 12.6.

| | fill | steady |
|---|---|---|
| seconds | 121.0 | 316.6 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13414 MiB | 22193 MiB |
| written, as Linux sent to the disk | 13440 MiB | 22236 MiB |
| read from the disk | 410 MiB | 10237 MiB |
| CPU seconds, all threads | 158.7 | 390.0 |
| slowest transaction, milliseconds | 22.5 | 12.3 |

| steady | |
|---|---|
| records a second, elapsed | 18952 |
| records a second, in the engine | 19246 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.26 |
| files at the end | 279, 1106 MiB |
| memory at most | 303 MiB |
| calls of merge operators | 6920696 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 442.6 s |
| of that, counted by Linux as waiting for a disk | 32.7 s |
| CPU time, all threads | 553.9 s |
| `nvme2n1`: read, written | 11125, 36385 MiB |
| speed, both ways | 113 MB/s |
| requests | 1847 a second, 60 KiB each |
| busy | 20% of the time |
| queue depth while busy | 1.9 |
