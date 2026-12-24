xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-long-b-3-publish.csv files=0 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 1720.3 | 1474.6 | 5636.1 | 8650.8 | 14603.3 |
| begin | 187500 | 2.6 | 1.3 | 2.5 | 376.8 | 3360.4 |
| `get` that finds a value | 8627690 | 6.4 | 1.6 | 49.2 | 417.8 | 4800.7 |
| `get` that finds none | 1212318 | 4.0 | 2.4 | 27.6 | 360.4 | 3489.4 |
| scan of a prefix | 1920032 | 70.1 | 21.5 | 655.4 | 1032.2 | 6679.6 |
| buffer the writes of a record | 6000000 | 1.8 | 0.9 | 8.7 | 20.0 | 407.8 |
| commit | 187500 | 621.9 | 376.8 | 4456.4 | 7077.9 | 10325.9 |
| in it, `apply` of a record | 5999823 | 18.9 | 7.7 | 67.6 | 1507.3 | 7626.9 |
| in it, `apply` that ends a cycle | 177 | 311.2 | 245.8 | 734.3 | 734.3 | 734.3 |

Slowest transactions, in milliseconds, and the second they ended at: 14.6 at 0.0, 13.5 at 0.1, 13.2 at 0.3, 12.7 at 0.1, 12.1 at 12.8, 11.8 at 149.9, 11.8 at 75.2, 11.5 at 288.5, 11.5 at 24.9, 11.4 at 28.8.

| | fill | steady |
|---|---|---|
| seconds | 124.1 | 327.4 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13414 MiB | 22195 MiB |
| written, as Linux sent to the disk | 13440 MiB | 22238 MiB |
| read from the disk | 420 MiB | 11391 MiB |
| CPU seconds, all threads | 162.8 | 396.8 |
| slowest transaction, milliseconds | 23.0 | 14.6 |

| steady | |
|---|---|
| records a second, elapsed | 18328 |
| records a second, in the engine | 18602 |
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
| time | 457.1 s |
| of that, counted by Linux as waiting for a disk | 35.8 s |
| CPU time, all threads | 565.1 s |
| `nvme2n1`: read, written | 12279, 36386 MiB |
| speed, both ways | 112 MB/s |
| requests | 1956 a second, 56 KiB each |
| busy | 21% of the time |
| queue depth while busy | 1.9 |
