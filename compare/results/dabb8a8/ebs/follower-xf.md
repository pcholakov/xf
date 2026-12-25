xf /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/follower-xf.csv records=400000 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 50203.4 | 47185.9 | 115343.4 | 318767.1 | 367556.9 |
| begin | 3125 | 23.2 | 20.0 | 143.4 | 286.7 | 372.2 |
| `get` that finds a value | 573967 | 31.9 | 2.2 | 917.5 | 1212.4 | 2602.4 |
| `get` that finds none | 82025 | 181.7 | 118.8 | 1048.6 | 1540.1 | 3176.7 |
| scan of a prefix | 127988 | 687.8 | 491.5 | 2228.2 | 3145.7 | 7747.9 |
| buffer the writes of a record | 400000 | 2.2 | 1.1 | 10.5 | 17.9 | 160.4 |
| commit | 3125 | 11103.4 | 7077.9 | 61866.0 | 301989.9 | 314632.4 |
| in it, `apply` of a record | 399989 | 79.2 | 31.2 | 868.4 | 1671.2 | 71642.8 |
| in it, `apply` that ends a cycle | 11 | 238264.0 | 230686.7 | 271743.6 | 271743.6 | 271743.6 |
| in it, `publish` | 11 | 23009.9 | 23593.0 | 24345.1 | 24345.1 | 24345.1 |

Slowest transactions, in milliseconds, and the second they ended at: 367.6 at 11.5, 334.0 at 114.4, 328.4 at 49.3, 312.9 at 101.2, 296.6 at 142.2, 289.0 at 127.4, 287.5 at 36.4, 286.7 at 87.8, 282.0 at 24.6, 280.5 at 75.5.

| | fill | steady |
|---|---|---|
| seconds | 401.0 | 157.1 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23487 MiB | 2365 MiB |
| written, as Linux sent to the disk | 23494 MiB | 2366 MiB |
| read from the disk | 3184 MiB | 2446 MiB |
| CPU seconds, all threads | 354.5 | 97.4 |
| slowest transaction, milliseconds | 287.3 | 367.6 |

| steady | |
|---|---|
| records a second, elapsed | 2546 |
| records a second, in the engine | 2550 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.80 |
| files at the end | 1755 MiB |
| memory at most | 397 MiB |
| calls of merge operators | 5085276 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 572.6 s |
| of that, counted by Linux as waiting for a disk | 83.1 s |
| CPU time, all threads | 459.4 s |
| `nvme1n1`: read, written | 6691, 26021 MiB |
| speed, both ways | 60 MB/s |
| requests | 484 a second, 121 KiB each |
| busy | 22% of the time |
| queue depth while busy | 3.8 |
