xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-long-3-publish.csv files=0 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 1692.2 | 1474.6 | 5636.1 | 8257.5 | 12874.1 |
| begin | 187500 | 2.6 | 1.3 | 2.6 | 368.6 | 3307.8 |
| `get` that finds a value | 8627690 | 6.3 | 1.6 | 49.2 | 409.6 | 4304.2 |
| `get` that finds none | 1212318 | 3.9 | 2.4 | 27.1 | 352.3 | 3278.8 |
| scan of a prefix | 1920032 | 68.7 | 21.0 | 655.4 | 1032.2 | 5654.2 |
| buffer the writes of a record | 6000000 | 1.8 | 0.9 | 8.7 | 19.5 | 183.7 |
| commit | 187500 | 614.5 | 368.6 | 4325.4 | 7077.9 | 10231.5 |
| in it, `apply` of a record | 5999823 | 18.7 | 7.6 | 65.5 | 1507.3 | 7614.8 |
| in it, `apply` that ends a cycle | 177 | 310.9 | 237.6 | 753.7 | 844.1 | 844.1 |

Slowest transactions, in milliseconds, and the second they ended at: 12.9 at 316.2, 12.3 at 0.0, 11.6 at 282.9, 11.6 at 180.7, 11.4 at 141.9, 11.4 at 295.6, 11.3 at 53.4, 11.3 at 0.1, 11.1 at 212.1, 11.0 at 202.9.

| | fill | steady |
|---|---|---|
| seconds | 121.4 | 322.1 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13414 MiB | 22195 MiB |
| written, as Linux sent to the disk | 13440 MiB | 22238 MiB |
| read from the disk | 419 MiB | 11423 MiB |
| CPU seconds, all threads | 158.8 | 391.4 |
| slowest transaction, milliseconds | 22.3 | 12.9 |

| steady | |
|---|---|
| records a second, elapsed | 18626 |
| records a second, in the engine | 18910 |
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
| time | 449.2 s |
| of that, counted by Linux as waiting for a disk | 33.8 s |
| CPU time, all threads | 555.6 s |
| `nvme2n1`: read, written | 12308, 36386 MiB |
| speed, both ways | 114 MB/s |
| requests | 1995 a second, 56 KiB each |
| busy | 21% of the time |
| queue depth while busy | 1.9 |
