xf /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=final/nvme/p24-full-xf.csv helper=1 stagger=140000 batch=2 records=2000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 24000000 | 226.3 | 35.8 | 327.7 | 4128.8 | 8126.5 | 12845.1 | 39071.5 |
| begin | 24000000 | 1.0 | 0.6 | 0.8 | 1.4 | 10.0 | 1212.4 | 26996.3 |
| `get` that finds a value | 68946090 | 12.0 | 1.7 | 21.5 | 46.1 | 2687.0 | 4849.7 | 19475.2 |
| `get` that finds none | 9774044 | 6.2 | 2.7 | 3.8 | 28.7 | 901.1 | 3997.7 | 20152.0 |
| scan of a prefix | 15360128 | 146.5 | 23.0 | 155.6 | 3211.3 | 5767.2 | 8912.9 | 38690.1 |
| buffer the writes of a record | 48000000 | 2.0 | 0.8 | 3.3 | 7.3 | 18.9 | 1540.1 | 14023.1 |
| commit | 24000000 | 90.5 | 25.1 | 55.3 | 2359.3 | 7471.1 | 12320.8 | 31790.7 |
| in it, `apply` of a record | 47998583 | 44.5 | 8.7 | 29.2 | 671.7 | 6160.4 | 10747.9 | 31772.8 |
| in it, `apply` that ends a cycle | 1417 | 405.7 | 303.1 | 524.3 | 3145.7 | 5062.5 | 5062.5 | 5062.5 |
| transaction of 128, while filling | 875213 | 7793.3 | 5636.1 | 17825.8 | 31457.3 | 45088.8 | 59768.8 | 83856.6 |

Slowest transactions, in milliseconds, and the second they ended at: 28.3 at 106.2, 27.7 at 14.9, 26.2 at 25.9, 25.7 at 194.2, 21.8 at 182.9, 20.3 at 188.2, 20.0 at 135.4, 19.7 at 15.0, 19.5 at 185.9, 19.2 at 187.8.

| | fill | steady |
|---|---|---|
| seconds | 291.8 | 232.9 |
| received, keys and values | 96758 MiB | 41752 MiB |
| written, as the program asked | 328240 MiB | 177179 MiB |
| written, as Linux sent to the disk | 328865 MiB | 177517 MiB |
| read from the disk | 7920 MiB | 56912 MiB |
| CPU seconds, all threads | 4607.6 | 3666.5 |
| slowest transaction, milliseconds | 83.9 | 39.1 |

| steady | |
|---|---|
| records a second, elapsed | 206134 |
| records a second, in the engine | 212138 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.25 |
| files at the end | 6775, 27051 MiB |
| memory at most | 6364 MiB |
| calls of merge operators | 98188692 |
| read | 118866422 found, 9774044 missing, digest ee06efe220224f06 |
| contents | 196091218 pairs, digest 49e93a66b4887256 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 602.0 s |
| of that, counted by Linux as waiting for a disk | 25.8 s |
| CPU time, all threads | 8348.3 s |
| `nvme2n1`: read, written | 74892, 518494 MiB |
| speed, both ways | 1034 MB/s |
| requests | 12847 a second, 79 KiB each |
| busy | 43% of the time |
| queue depth while busy | 6.4 |
