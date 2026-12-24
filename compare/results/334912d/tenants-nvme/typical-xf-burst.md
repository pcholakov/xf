xf /mnt/nvme/xf-together/store retained=200000 timeline=results/typical-xf-burst.csv tenants=60 burst=80 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 117.3 | 35.8 | 835.6 | 2490.4 | 6921.3 |
| begin | 200000 | 0.5 | 0.5 | 1.1 | 1.8 | 42.7 |
| `get` that finds a value | 575365 | 4.3 | 1.3 | 32.8 | 286.7 | 712.5 |
| `get` that finds none | 80660 | 2.3 | 1.9 | 15.1 | 33.8 | 392.3 |
| scan of a prefix | 128048 | 45.6 | 15.9 | 393.2 | 688.1 | 1216.0 |
| buffer the writes of a record | 400000 | 1.1 | 0.5 | 5.1 | 12.5 | 39.7 |
| commit | 200000 | 72.2 | 22.0 | 507.9 | 2424.8 | 6916.7 |
| in it, `apply` of a record | 399989 | 35.5 | 10.0 | 278.5 | 1900.5 | 5072.5 |
| in it, `apply` that ends a cycle | 11 | 2403.0 | 1835.0 | 4262.6 | 4262.6 | 4262.6 |
| in it, `publish` | 11 | 2725.5 | 2687.0 | 3404.7 | 3404.7 | 3404.7 |

Slowest transactions, in milliseconds, and the second they ended at: 6.9 at 9.9, 6.4 at 11.8, 6.3 at 8.0, 6.3 at 1.9, 6.0 at 20.1, 5.8 at 6.1, 5.8 at 0.0, 5.4 at 18.5, 5.3 at 22.4, 5.2 at 14.0.

| | fill | steady |
|---|---|---|
| seconds | 140.7 | 23.8 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13450 MiB | 1398 MiB |
| written, as Linux sent to the disk | 13476 MiB | 1401 MiB |
| read from the disk | 396 MiB | 483 MiB |
| CPU seconds, all threads | 132.0 | 20.3 |
| slowest transaction, milliseconds | 34.9 | 6.9 |

| steady | |
|---|---|
| records a second, elapsed | 16831 |
| records a second, in the engine | 17056 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.03 |
| files at the end | 268, 1070 MiB |
| memory at most | 278 MiB |
| calls of merge operators | 2888585 |
| read | 991507 found, 80660 missing, digest acd6c524f45c55c5 |
| contents | 8147578 pairs, digest 2ceb15477ecbc1fb |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 168.6 s |
| of that, counted by Linux as waiting for a disk | 6.8 s |
| CPU time, all threads | 156.1 s |
| `nvme2n1`: read, written | 1244, 15149 MiB |
| speed, both ways | 102 MB/s |
| requests | 1136 a second, 88 KiB each |
| busy | 6% of the time |
| queue depth while busy | 4.6 |
