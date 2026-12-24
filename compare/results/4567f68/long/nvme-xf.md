xf /mnt/nvme/xf-levels/store retained=200000 batch=2 records=6000000 timeline=results/nvme-2-fixed.csv

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3000000 | 180.7 | 34.8 | 1310.7 | 11534.3 | 77894.0 |
| begin | 3000000 | 0.9 | 0.8 | 2.6 | 9.7 | 293.2 |
| `get` that finds a value | 8627690 | 8.4 | 1.4 | 151.6 | 409.6 | 1104.7 |
| `get` that finds none | 1212318 | 36.3 | 16.9 | 368.6 | 639.0 | 1195.9 |
| scan of a prefix | 1920032 | 104.2 | 33.8 | 802.8 | 1179.6 | 1684.6 |
| buffer the writes of a record | 6000000 | 1.4 | 0.7 | 6.1 | 14.6 | 399.3 |
| commit | 3000000 | 71.4 | 20.5 | 507.9 | 11534.3 | 77882.9 |
| in it, `apply` of a record | 5999823 | 33.1 | 7.8 | 303.1 | 950.3 | 30226.1 |
| in it, `apply` that ends a cycle | 177 | 59358.4 | 59768.8 | 66060.3 | 68307.4 | 68307.4 |
| in it, `publish` | 177 | 9409.9 | 9437.2 | 12320.8 | 12545.1 | 12545.1 |

Slowest transactions, in milliseconds, and the second they ended at: 77.9 at 442.6, 74.7 at 524.1, 74.2 at 16.8, 73.9 at 314.5, 73.1 at 546.1, 72.8 at 436.3, 72.4 at 161.0, 72.3 at 4.7, 72.1 at 145.4, 72.1 at 10.8.

| | fill | steady |
|---|---|---|
| seconds | 123.7 | 547.4 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 23168 MiB | 37191 MiB |
| written, as Linux sent to the disk | 23175 MiB | 37202 MiB |
| read from the disk | 2273 MiB | 49905 MiB |
| CPU seconds, all threads | 115.9 | 348.9 |
| slowest transaction, milliseconds | 73.2 | 77.9 |

| steady | |
|---|---|
| records a second, elapsed | 10960 |
| records a second, in the engine | 11070 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.13 |
| files at the end | 1901 MiB |
| memory at most | 321 MiB |
| calls of merge operators | 9134457 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 677.0 s |
| of that, counted by Linux as waiting for a disk | 121.4 s |
| CPU time, all threads | 469.4 s |
| `nvme2n1`: read, written | 53384, 60763 MiB |
| speed, both ways | 177 MB/s |
| requests | 3631 a second, 48 KiB each |
| busy | 31% of the time |
| queue depth while busy | 2.6 |
