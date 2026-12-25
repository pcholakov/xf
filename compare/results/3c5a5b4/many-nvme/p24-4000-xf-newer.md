xf /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-4000-xf-newer.csv helper=1 batch=32 rate=4000 records=800000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 16121411 | 66.6 | 16.9 | 720.9 | 4587.5 | 45143.2 |
| begin | 16121411 | 2.5 | 1.1 | 3.6 | 286.7 | 23660.1 |
| `get` that finds a value | 27558926 | 7.0 | 2.0 | 46.1 | 335.9 | 13395.8 |
| `get` that finds none | 3928977 | 4.4 | 3.1 | 28.2 | 131.1 | 9202.6 |
| scan of a prefix | 6144128 | 69.6 | 22.5 | 655.4 | 3997.7 | 17031.7 |
| buffer the writes of a record | 19200000 | 1.8 | 1.0 | 8.2 | 16.9 | 13021.2 |
| commit | 16121411 | 22.2 | 10.5 | 184.3 | 917.5 | 41641.5 |
| in it, `apply` of a record | 19199448 | 17.9 | 10.2 | 71.7 | 655.4 | 22808.2 |
| in it, `apply` that ends a cycle | 552 | 384.2 | 335.9 | 1933.3 | 5784.0 | 5784.0 |
| record, from arrival to commit | 19200000 | 728.0 | 81.9 | 10747.9 | 39845.9 | 137698.0 |

Slowest transactions, in milliseconds, and the second they ended at: 31.5 at 168.5, 30.1 at 92.2, 28.1 at 59.3, 24.1 at 143.1, 22.6 at 100.7, 20.5 at 151.5, 17.9 at 83.7, 17.9 at 58.3, 16.9 at 117.6, 16.5 at 0.1.

| | fill | steady |
|---|---|---|
| seconds | 292.9 | 200.0 |
| received, keys and values | 95359 MiB | 16701 MiB |
| written, as the program asked | 323105 MiB | 69417 MiB |
| written, as Linux sent to the disk | 323720 MiB | 69549 MiB |
| read from the disk | 5904 MiB | 22418 MiB |
| CPU seconds, all threads | 4642.0 | 1571.1 |
| slowest transaction, milliseconds | 90.3 | 45.1 |

| steady | |
|---|---|
| records a second, elapsed | 95995 |
| records a second, in the engine | 429130 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.16 |
| files at the end | 6566, 26142 MiB |
| memory at most | 6139 MiB |
| calls of merge operators | 76237753 |
| read | 47527146 found, 3928977 missing, digest 4951646f5e24cffe |
| contents | 195811135 pairs, digest b303b7e85c39e92e |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 557.0 s |
| of that, counted by Linux as waiting for a disk | 15.3 s |
| CPU time, all threads | 6273.3 s |
| `nvme2n1`: read, written | 37711, 402301 MiB |
| speed, both ways | 828 MB/s |
| requests | 9140 a second, 89 KiB each |
| busy | 32% of the time |
| queue depth while busy | 6.5 |
