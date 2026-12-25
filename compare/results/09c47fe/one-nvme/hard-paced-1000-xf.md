xf /mnt/nvme/xf-v4/store partitions=1 retained=200000 timeline=final/nvme/hard-paced-1000-xf.csv helper=1 random=100 batch=32 rate=1000 records=300000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 299831 | 85.8 | 30.2 | 84.0 | 1015.8 | 1736.7 | 2424.8 | 3292.8 |
| begin | 299831 | 2.8 | 3.1 | 3.1 | 4.1 | 10.0 | 426.0 | 950.2 |
| `get` that finds a value | 430450 | 18.2 | 5.1 | 26.1 | 344.1 | 458.8 | 589.8 | 963.9 |
| `get` that finds none | 61566 | 6.4 | 4.2 | 6.9 | 39.9 | 360.4 | 466.9 | 569.8 |
| scan of a prefix | 96024 | 96.6 | 24.6 | 344.1 | 704.5 | 983.0 | 1278.0 | 1596.0 |
| buffer the writes of a record | 300000 | 2.7 | 2.0 | 4.7 | 7.6 | 12.5 | 26.1 | 372.7 |
| commit | 299831 | 22.0 | 16.9 | 37.9 | 67.6 | 204.8 | 589.8 | 1886.3 |
| in it, `apply` of a record | 299992 | 20.7 | 15.4 | 35.8 | 65.5 | 196.6 | 589.8 | 1884.2 |
| in it, `apply` that ends a cycle | 8 | 272.7 | 270.3 | 302.6 | 302.6 | 302.6 | 302.6 | 302.6 |
| record, from arrival to commit | 300000 | 156.0 | 98.3 | 159.7 | 1114.1 | 1867.8 | 2818.0 | 4546.2 |
| transaction of 128, while filling | 35944 | 2955.7 | 1736.7 | 6422.5 | 11010.0 | 17301.5 | 19922.9 | 21393.6 |

Slowest transactions, in milliseconds, and the second they ended at: 3.3 at 0.4, 3.2 at 0.4, 3.1 at 0.5, 3.0 at 25.7, 2.9 at 0.5, 2.9 at 0.7, 2.9 at 0.6, 2.9 at 0.1, 2.7 at 0.7, 2.7 at 0.5.

| | fill | steady |
|---|---|---|
| seconds | 108.6 | 300.0 |
| received, keys and values | 3973 MiB | 261 MiB |
| written, as the program asked | 22559 MiB | 1780 MiB |
| written, as Linux sent to the disk | 22603 MiB | 1783 MiB |
| read from the disk | 2743 MiB | 1476 MiB |
| CPU seconds, all threads | 131.2 | 28.1 |
| slowest transaction, milliseconds | 21.4 | 3.3 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 11658 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 6.83 |
| files at the end | 256, 1753 MiB |
| memory at most | 271 MiB |
| calls of merge operators | 2838244 |
| read | 742528 found, 61566 missing, digest 7b9ef71bdb771285 |
| contents | 8151965 pairs, digest 92f05902dba56a3d |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 412.4 s |
| of that, counted by Linux as waiting for a disk | 10.8 s |
| CPU time, all threads | 162.9 s |
| `nvme2n1`: read, written | 5377, 24773 MiB |
| speed, both ways | 77 MB/s |
| requests | 833 a second, 90 KiB each |
| busy | 4% of the time |
| queue depth while busy | 4.6 |
