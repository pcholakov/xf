xf /mnt/nvme/xf-levels/store retained=200000 batch=2 records=6000000 timeline=results/nvme-3-fixed.csv

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3000000 | 180.7 | 34.8 | 1310.7 | 11534.3 | 72993.9 |
| begin | 3000000 | 0.9 | 0.8 | 2.6 | 11.0 | 214.7 |
| `get` that finds a value | 8627690 | 8.3 | 1.4 | 147.5 | 409.6 | 1158.5 |
| `get` that finds none | 1212318 | 36.1 | 16.9 | 368.6 | 655.4 | 1171.0 |
| scan of a prefix | 1920032 | 104.5 | 33.8 | 802.8 | 1179.6 | 1684.9 |
| buffer the writes of a record | 6000000 | 1.4 | 0.7 | 6.1 | 14.8 | 540.5 |
| commit | 3000000 | 71.6 | 20.5 | 507.9 | 11534.3 | 72988.9 |
| in it, `apply` of a record | 5999823 | 33.2 | 7.8 | 303.1 | 966.7 | 30654.2 |
| in it, `apply` that ends a cycle | 177 | 59257.3 | 59768.8 | 63229.1 | 63229.1 | 63229.1 |
| in it, `publish` | 177 | 9432.5 | 9437.2 | 11796.5 | 12244.8 | 12244.8 |

Slowest transactions, in milliseconds, and the second they ended at: 73.0 at 188.8, 72.9 at 487.4, 72.9 at 332.7, 72.8 at 224.5, 72.8 at 298.1, 72.7 at 148.3, 72.6 at 393.6, 72.4 at 493.3, 72.3 at 314.4, 72.1 at 341.6.

| | fill | steady |
|---|---|---|
| seconds | 123.8 | 547.7 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 23168 MiB | 37191 MiB |
| written, as Linux sent to the disk | 23175 MiB | 37202 MiB |
| read from the disk | 2273 MiB | 49783 MiB |
| CPU seconds, all threads | 115.9 | 349.4 |
| slowest transaction, milliseconds | 71.6 | 73.0 |

| steady | |
|---|---|
| records a second, elapsed | 10955 |
| records a second, in the engine | 11066 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.13 |
| files at the end | 1901 MiB |
| memory at most | 318 MiB |
| calls of merge operators | 9134457 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 677.4 s |
| of that, counted by Linux as waiting for a disk | 118.9 s |
| CPU time, all threads | 470.0 s |
| `nvme2n1`: read, written | 53258, 60762 MiB |
| speed, both ways | 177 MB/s |
| requests | 3621 a second, 48 KiB each |
| busy | 31% of the time |
| queue depth while busy | 2.6 |
