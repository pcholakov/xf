xf /mnt/ebs/xf-together/store retained=200000 timeline=results-ebs/typical-xf-burst.csv tenants=60 burst=80 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 224.8 | 38.9 | 2490.4 | 8650.8 | 32297.9 |
| begin | 200000 | 0.6 | 0.5 | 1.5 | 2.1 | 39.6 |
| `get` that finds a value | 575365 | 10.0 | 1.4 | 37.9 | 966.7 | 1926.2 |
| `get` that finds none | 80660 | 3.1 | 2.1 | 17.4 | 39.9 | 1139.3 |
| scan of a prefix | 128048 | 134.1 | 20.5 | 1638.4 | 2359.3 | 3799.5 |
| buffer the writes of a record | 400000 | 1.2 | 0.6 | 6.1 | 15.6 | 308.1 |
| commit | 200000 | 105.9 | 24.6 | 802.8 | 8257.5 | 32086.4 |
| in it, `apply` of a record | 399989 | 51.7 | 11.0 | 311.3 | 7864.3 | 13262.5 |
| in it, `apply` that ends a cycle | 11 | 8271.0 | 7209.0 | 14444.7 | 14444.7 | 14444.7 |
| in it, `publish` | 11 | 17683.5 | 17825.8 | 18107.1 | 18107.1 | 18107.1 |

Slowest transactions, in milliseconds, and the second they ended at: 32.3 at 16.6, 32.1 at 5.5, 31.9 at 23.0, 27.6 at 19.8, 26.7 at 38.5, 26.6 at 13.4, 25.7 at 34.5, 25.6 at 31.1, 25.1 at 9.7, 24.7 at 41.7.

| | fill | steady |
|---|---|---|
| seconds | 195.3 | 45.3 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13450 MiB | 1398 MiB |
| written, as Linux sent to the disk | 13476 MiB | 1401 MiB |
| read from the disk | 403 MiB | 486 MiB |
| CPU seconds, all threads | 135.4 | 22.4 |
| slowest transaction, milliseconds | 54.4 | 32.3 |

| steady | |
|---|---|
| records a second, elapsed | 8825 |
| records a second, in the engine | 8898 |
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
| time | 247.6 s |
| of that, counted by Linux as waiting for a disk | 50.9 s |
| CPU time, all threads | 162.0 s |
| `nvme1n1`: read, written | 1254, 15138 MiB |
| speed, both ways | 69 MB/s |
| requests | 536 a second, 126 KiB each |
| busy | 33% of the time |
| queue depth while busy | 3.2 |
