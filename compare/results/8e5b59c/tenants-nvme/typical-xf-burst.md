xf /mnt/nvme/xf-compare/tenants/store retained=200000 timeline=results-tenants/nvme/typical-xf-burst.csv tenants=60 burst=80 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 143.3 | 39.9 | 1310.7 | 2490.4 | 7331.0 |
| begin | 200000 | 0.6 | 0.5 | 1.5 | 3.8 | 88.2 |
| `get` that finds a value | 575365 | 5.7 | 1.4 | 100.4 | 319.5 | 735.7 |
| `get` that finds none | 80660 | 19.8 | 16.9 | 143.4 | 376.8 | 914.5 |
| scan of a prefix | 128048 | 90.6 | 33.8 | 622.6 | 950.3 | 1281.0 |
| buffer the writes of a record | 400000 | 1.1 | 0.6 | 5.5 | 13.1 | 103.5 |
| commit | 200000 | 58.1 | 22.5 | 507.9 | 2293.8 | 7326.6 |
| in it, `apply` of a record | 399989 | 28.4 | 10.5 | 241.7 | 1966.1 | 3933.8 |
| in it, `apply` that ends a cycle | 11 | 2829.0 | 3145.7 | 3877.3 | 3877.3 | 3877.3 |
| in it, `publish` | 11 | 2797.4 | 2818.0 | 3615.5 | 3615.5 | 3615.5 |

Slowest transactions, in milliseconds, and the second they ended at: 7.3 at 12.1, 7.2 at 22.0, 6.4 at 4.8, 6.2 at 26.8, 6.0 at 7.3, 6.0 at 9.8, 6.0 at 2.2, 5.9 at 16.9, 5.0 at 24.3, 4.9 at 14.5.

| | fill | steady |
|---|---|---|
| seconds | 116.5 | 29.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23354 MiB | 2452 MiB |
| written, as Linux sent to the disk | 23399 MiB | 2457 MiB |
| read from the disk | 2233 MiB | 2164 MiB |
| CPU seconds, all threads | 100.8 | 19.2 |
| slowest transaction, milliseconds | 28.8 | 7.3 |

| steady | |
|---|---|
| records a second, elapsed | 13791 |
| records a second, in the engine | 13954 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.06 |
| files at the end | 257, 1771 MiB |
| memory at most | 260 MiB |
| calls of merge operators | 2888585 |
| read | 991507 found, 80660 missing, digest acd6c524f45c55c5 |
| contents | 8147578 pairs, digest 2ceb15477ecbc1fb |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 150.6 s |
| of that, counted by Linux as waiting for a disk | 13.3 s |
| CPU time, all threads | 124.1 s |
| `nvme2n1`: read, written | 5472, 26268 MiB |
| speed, both ways | 221 MB/s |
| requests | 2669 a second, 81 KiB each |
| busy | 15% of the time |
| queue depth while busy | 3.9 |
