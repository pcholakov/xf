xf /mnt/nvme/xf-pauses/store retained=200000 helper=0 timeline=results/nvme-fast-helper0.csv batch=32 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12500 | 2351.9 | 1966.1 | 7340.0 | 11534.3 | 17425.7 |
| begin | 12500 | 1.2 | 1.1 | 1.9 | 10.2 | 30.3 |
| `get` that finds a value | 573967 | 5.9 | 1.4 | 114.7 | 311.3 | 843.3 |
| `get` that finds none | 82025 | 20.1 | 16.9 | 147.5 | 376.8 | 675.2 |
| scan of a prefix | 127988 | 93.6 | 34.8 | 639.0 | 950.3 | 1455.7 |
| buffer the writes of a record | 400000 | 1.6 | 0.8 | 7.2 | 15.6 | 125.6 |
| commit | 12500 | 941.4 | 352.3 | 5111.8 | 8650.8 | 15743.0 |
| in it, `apply` of a record | 399989 | 28.9 | 10.5 | 254.0 | 1998.8 | 4014.7 |
| in it, `apply` that ends a cycle | 11 | 1178.1 | 999.4 | 3097.7 | 3097.7 | 3097.7 |
| in it, `publish` | 11 | 2933.5 | 2818.0 | 3908.2 | 3908.2 | 3908.2 |

Slowest transactions, in milliseconds, and the second they ended at: 17.4 at 9.9, 17.2 at 2.2, 15.7 at 24.7, 15.1 at 14.8, 14.8 at 19.9, 14.4 at 7.3, 13.1 at 22.2, 12.8 at 4.8, 12.7 at 12.2, 12.7 at 17.5.

| | fill | steady |
|---|---|---|
| seconds | 115.6 | 29.7 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23354 MiB | 2515 MiB |
| written, as Linux sent to the disk | 23399 MiB | 2520 MiB |
| read from the disk | 2235 MiB | 2290 MiB |
| CPU seconds, all threads | 101.6 | 19.4 |
| slowest transaction, milliseconds | 27.3 | 17.4 |

| steady | |
|---|---|
| records a second, elapsed | 13482 |
| records a second, in the engine | 13606 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.24 |
| files at the end | 261, 1789 MiB |
| memory at most | 263 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 150.5 s |
| of that, counted by Linux as waiting for a disk | 12.7 s |
| CPU time, all threads | 125.2 s |
| `nvme2n1`: read, written | 5644, 26307 MiB |
| speed, both ways | 223 MB/s |
| requests | 2710 a second, 80 KiB each |
| busy | 15% of the time |
| queue depth while busy | 3.9 |
