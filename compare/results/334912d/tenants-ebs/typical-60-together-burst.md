together /mnt/ebs/xf-together/store retained=200000 timeline=results-ebs/typical-60-together-burst.csv tenants=60 burst=80 table_kib=2048 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 255.9 | 33.8 | 5636.1 | 7602.2 | 20556.1 |
| begin | 200000 | 0.1 | 0.1 | 0.3 | 0.4 | 22.2 |
| `get` that finds a value | 575365 | 11.8 | 1.6 | 52.2 | 999.4 | 2978.4 |
| `get` that finds none | 80660 | 2.8 | 2.0 | 16.4 | 36.9 | 1424.6 |
| scan of a prefix | 128048 | 127.6 | 15.1 | 1343.5 | 2064.4 | 4082.9 |
| buffer the writes of a record | 400000 | 2.0 | 1.5 | 8.7 | 21.5 | 118.9 |
| commit | 200000 | 134.9 | 21.0 | 5505.0 | 7209.0 | 20551.6 |
| in it, `apply` of a record | 399989 | 65.9 | 9.0 | 249.9 | 6946.8 | 12288.9 |
| in it, `apply` that defines a root | 11 | 1230.0 | 1245.2 | 1290.7 | 1290.7 | 1290.7 |
| in it, `publish` | 11 | 18253.2 | 18874.4 | 19260.8 | 19260.8 | 19260.8 |

Slowest transactions, in milliseconds, and the second they ended at: 20.6 at 43.3, 20.5 at 29.0, 20.3 at 24.6, 20.1 at 4.3, 20.0 at 8.6, 19.9 at 47.6, 19.7 at 20.6, 19.4 at 33.8, 19.3 at 12.9, 19.0 at 38.4.

| | fill | steady |
|---|---|---|
| seconds | 327.0 | 51.6 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10832 MiB | 824 MiB |
| written, as Linux sent to the disk | 10921 MiB | 832 MiB |
| read from the disk | 1175 MiB | 367 MiB |
| CPU seconds, all threads | 130.6 | 18.9 |
| slowest transaction, milliseconds | 92.9 | 20.6 |

| steady | |
|---|---|
| records a second, elapsed | 7759 |
| records a second, in the engine | 7817 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 2.39 |
| files at the end | 1110, 1009 MiB |
| memory at most | 359 MiB |
| calls of merge operators | 2888585 |
| read | 991507 found, 80660 missing, digest acd6c524f45c55c5 |
| contents | 8147578 pairs, digest 2ceb15477ecbc1fb |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 387.7 s |
| of that, counted by Linux as waiting for a disk | 120.0 s |
| CPU time, all threads | 155.1 s |
| `nvme1n1`: read, written | 2004, 12918 MiB |
| speed, both ways | 40 MB/s |
| requests | 531 a second, 74 KiB each |
| busy | 55% of the time |
| queue depth while busy | 1.4 |
