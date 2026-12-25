xf /mnt/nvme/xf-v4/store partitions=1 retained=200000 timeline=final/nvme/paced-1000-xf.csv helper=1 batch=32 rate=1000 records=300000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 299959 | 62.9 | 29.7 | 88.1 | 639.0 | 1278.0 | 1998.8 | 2743.1 |
| begin | 299959 | 2.7 | 3.1 | 3.2 | 3.4 | 9.7 | 360.4 | 861.6 |
| `get` that finds a value | 430450 | 9.6 | 5.1 | 24.6 | 59.4 | 352.3 | 466.9 | 950.5 |
| `get` that finds none | 61566 | 5.3 | 4.4 | 6.9 | 38.9 | 62.5 | 344.1 | 676.4 |
| scan of a prefix | 96024 | 66.3 | 23.0 | 196.6 | 483.3 | 802.8 | 1114.1 | 1376.9 |
| buffer the writes of a record | 300000 | 2.6 | 2.0 | 4.7 | 7.6 | 11.8 | 24.1 | 442.4 |
| commit | 299959 | 21.4 | 16.4 | 36.9 | 64.5 | 192.5 | 507.9 | 2097.7 |
| in it, `apply` of a record | 299992 | 20.2 | 15.1 | 35.8 | 62.5 | 188.4 | 507.9 | 2095.2 |
| in it, `apply` that ends a cycle | 8 | 261.1 | 249.9 | 332.4 | 332.4 | 332.4 | 332.4 | 332.4 |
| record, from arrival to commit | 300000 | 129.3 | 96.3 | 159.7 | 720.9 | 1376.3 | 2097.2 | 3781.2 |
| transaction of 128, while filling | 35944 | 3395.1 | 1867.8 | 7471.1 | 12320.8 | 17301.5 | 20971.5 | 21845.4 |

Slowest transactions, in milliseconds, and the second they ended at: 2.7 at 0.4, 2.7 at 4.2, 2.5 at 0.2, 2.5 at 296.9, 2.4 at 31.0, 2.4 at 25.7, 2.3 at 229.2, 2.2 at 0.3, 2.2 at 0.2, 2.2 at 0.1.

| | fill | steady |
|---|---|---|
| seconds | 124.2 | 300.0 |
| received, keys and values | 3973 MiB | 261 MiB |
| written, as the program asked | 13414 MiB | 1085 MiB |
| written, as Linux sent to the disk | 13440 MiB | 1087 MiB |
| read from the disk | 412 MiB | 402 MiB |
| CPU seconds, all threads | 153.1 | 28.7 |
| slowest transaction, milliseconds | 21.8 | 2.7 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 15893 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.17 |
| files at the end | 256, 1021 MiB |
| memory at most | 272 MiB |
| calls of merge operators | 2838244 |
| read | 742528 found, 61566 missing, digest fe267ae81a8761cc |
| contents | 8151965 pairs, digest 7f8830936df0f116 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 427.9 s |
| of that, counted by Linux as waiting for a disk | 4.9 s |
| CPU time, all threads | 185.3 s |
| `nvme2n1`: read, written | 1173, 14797 MiB |
| speed, both ways | 39 MB/s |
| requests | 421 a second, 91 KiB each |
| busy | 2% of the time |
| queue depth while busy | 5.4 |
