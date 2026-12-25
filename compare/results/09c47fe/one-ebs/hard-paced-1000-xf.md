xf /mnt/ebs/xf-v4/store partitions=1 retained=200000 timeline=final/ebs/hard-paced-1000-xf.csv helper=1 random=100 batch=32 rate=1000 records=300000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 281593 | 199.8 | 28.2 | 86.0 | 3276.8 | 5636.1 | 9437.2 | 21950.1 |
| begin | 281593 | 2.5 | 3.1 | 3.4 | 3.5 | 10.2 | 434.2 | 770.4 |
| `get` that finds a value | 430450 | 47.1 | 3.2 | 26.1 | 999.4 | 1638.4 | 3342.3 | 6522.4 |
| `get` that finds none | 61566 | 9.5 | 4.1 | 6.8 | 37.9 | 1048.6 | 1900.5 | 3948.8 |
| scan of a prefix | 96024 | 291.4 | 27.1 | 1015.8 | 2228.2 | 3866.6 | 6160.4 | 7629.3 |
| buffer the writes of a record | 300000 | 2.5 | 1.9 | 4.6 | 7.8 | 13.3 | 31.2 | 440.7 |
| commit | 281593 | 21.3 | 16.1 | 37.9 | 71.7 | 233.5 | 720.9 | 1905.2 |
| in it, `apply` of a record | 299992 | 18.9 | 14.3 | 34.8 | 62.5 | 200.7 | 639.0 | 1902.4 |
| in it, `apply` that ends a cycle | 8 | 286.3 | 254.0 | 373.8 | 373.8 | 373.8 | 373.8 | 373.8 |
| record, from arrival to commit | 300000 | 461.2 | 102.4 | 1507.3 | 4849.7 | 11796.5 | 28835.8 | 38727.4 |
| transaction of 128, while filling | 35944 | 5274.3 | 2424.8 | 12582.9 | 22020.1 | 30933.0 | 35651.6 | 42185.9 |

Slowest transactions, in milliseconds, and the second they ended at: 22.0 at 1.9, 20.6 at 0.3, 18.5 at 0.3, 16.9 at 0.2, 16.7 at 1.9, 15.3 at 1.9, 14.8 at 0.8, 14.4 at 0.5, 13.3 at 0.5, 12.9 at 0.4.

| | fill | steady |
|---|---|---|
| seconds | 192.0 | 300.0 |
| received, keys and values | 3973 MiB | 261 MiB |
| written, as the program asked | 22559 MiB | 1780 MiB |
| written, as Linux sent to the disk | 22603 MiB | 1783 MiB |
| read from the disk | 2745 MiB | 1477 MiB |
| CPU seconds, all threads | 134.1 | 27.5 |
| slowest transaction, milliseconds | 42.2 | 22.0 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 5332 |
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
| time | 500.3 s |
| of that, counted by Linux as waiting for a disk | 69.9 s |
| CPU time, all threads | 165.6 s |
| `nvme1n1`: read, written | 5376, 24756 MiB |
| speed, both ways | 63 MB/s |
| requests | 492 a second, 125 KiB each |
| busy | 28% of the time |
| queue depth while busy | 3.2 |
