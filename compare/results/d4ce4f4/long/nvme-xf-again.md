xf /mnt/nvme/xf-levels/store retained=200000 batch=2 records=6000000 timeline=results/nvme-4-base.csv

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3000000 | 204.3 | 36.9 | 1507.3 | 11272.2 | 75182.0 |
| begin | 3000000 | 0.9 | 0.8 | 2.6 | 10.5 | 326.1 |
| `get` that finds a value | 8627690 | 11.6 | 1.5 | 241.7 | 483.3 | 1215.5 |
| `get` that finds none | 1212318 | 56.8 | 18.9 | 442.4 | 737.3 | 1215.5 |
| scan of a prefix | 1920032 | 115.5 | 35.8 | 852.0 | 1179.6 | 1841.9 |
| buffer the writes of a record | 6000000 | 1.4 | 0.7 | 6.3 | 14.8 | 526.0 |
| commit | 3000000 | 70.3 | 21.5 | 442.4 | 11272.2 | 75172.8 |
| in it, `apply` of a record | 5999823 | 32.5 | 9.0 | 249.9 | 1441.8 | 30668.7 |
| in it, `apply` that ends a cycle | 177 | 59262.0 | 59768.8 | 63963.1 | 65787.3 | 65787.3 |
| in it, `publish` | 177 | 9656.3 | 9699.3 | 12845.1 | 12932.9 | 12932.9 |

Slowest transactions, in milliseconds, and the second they ended at: 75.2 at 604.9, 75.0 at 428.0, 74.9 at 242.9, 72.9 at 333.0, 72.8 at 400.4, 72.7 at 267.5, 72.6 at 536.6, 72.1 at 274.7, 72.0 at 36.6, 72.0 at 72.4.

| | fill | steady |
|---|---|---|
| seconds | 125.0 | 618.5 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 23587 MiB | 36445 MiB |
| written, as Linux sent to the disk | 23594 MiB | 36456 MiB |
| read from the disk | 2828 MiB | 56759 MiB |
| CPU seconds, all threads | 116.6 | 369.7 |
| slowest transaction, milliseconds | 70.6 | 75.2 |

| steady | |
|---|---|
| records a second, elapsed | 9700 |
| records a second, in the engine | 9791 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 6.99 |
| files at the end | 2591 MiB |
| memory at most | 323 MiB |
| calls of merge operators | 9134232 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 751.3 s |
| of that, counted by Linux as waiting for a disk | 142.1 s |
| CPU time, all threads | 492.2 s |
| `nvme2n1`: read, written | 61468, 60438 MiB |
| speed, both ways | 170 MB/s |
| requests | 3872 a second, 43 KiB each |
| busy | 35% of the time |
| queue depth while busy | 2.4 |
