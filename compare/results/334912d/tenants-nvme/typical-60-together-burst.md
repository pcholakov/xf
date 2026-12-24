together /mnt/nvme/xf-together/store retained=200000 timeline=results/typical-60-together-burst.csv tenants=60 burst=80 table_kib=2048 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 102.3 | 30.2 | 999.4 | 1671.2 | 6243.0 |
| begin | 200000 | 0.1 | 0.1 | 0.2 | 0.4 | 26.7 |
| `get` that finds a value | 575365 | 4.5 | 1.5 | 46.1 | 270.3 | 522.6 |
| `get` that finds none | 80660 | 2.2 | 1.8 | 14.1 | 32.3 | 320.0 |
| scan of a prefix | 128048 | 38.9 | 12.0 | 335.9 | 557.1 | 1003.9 |
| buffer the writes of a record | 400000 | 1.8 | 1.4 | 6.4 | 16.1 | 166.0 |
| commit | 200000 | 59.9 | 18.9 | 884.7 | 1572.9 | 6238.3 |
| in it, `apply` of a record | 399989 | 28.9 | 7.9 | 229.4 | 1343.5 | 2593.7 |
| in it, `apply` that defines a root | 11 | 1132.0 | 1146.9 | 1216.6 | 1216.6 | 1216.6 |
| in it, `publish` | 11 | 4038.6 | 4325.4 | 5038.4 | 5038.4 | 5038.4 |

Slowest transactions, in milliseconds, and the second they ended at: 6.2 at 17.1, 5.8 at 15.1, 5.7 at 1.5, 5.6 at 3.1, 5.4 at 4.8, 5.4 at 8.0, 5.3 at 6.4, 5.1 at 9.7, 4.6 at 13.3, 4.4 at 19.0.

| | fill | steady |
|---|---|---|
| seconds | 145.2 | 20.8 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10832 MiB | 824 MiB |
| written, as Linux sent to the disk | 10921 MiB | 832 MiB |
| read from the disk | 1187 MiB | 372 MiB |
| CPU seconds, all threads | 123.3 | 16.6 |
| slowest transaction, milliseconds | 35.3 | 6.2 |

| steady | |
|---|---|
| records a second, elapsed | 19253 |
| records a second, in the engine | 19550 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 2.39 |
| files at the end | 1110, 1009 MiB |
| memory at most | 360 MiB |
| calls of merge operators | 2888585 |
| read | 991507 found, 80660 missing, digest acd6c524f45c55c5 |
| contents | 8147578 pairs, digest 2ceb15477ecbc1fb |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 171.7 s |
| of that, counted by Linux as waiting for a disk | 10.0 s |
| CPU time, all threads | 144.9 s |
| `nvme2n1`: read, written | 2021, 12986 MiB |
| speed, both ways | 92 MB/s |
| requests | 1477 a second, 61 KiB each |
| busy | 9% of the time |
| queue depth while busy | 1.8 |
