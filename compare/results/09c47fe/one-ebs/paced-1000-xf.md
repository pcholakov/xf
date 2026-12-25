xf /mnt/ebs/xf-v4/store partitions=1 retained=200000 timeline=final/ebs/paced-1000-xf.csv helper=1 batch=32 rate=1000 records=300000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 297839 | 80.5 | 13.1 | 69.6 | 1703.9 | 3342.3 | 5505.0 | 10543.2 |
| begin | 297839 | 0.8 | 0.5 | 0.7 | 1.5 | 6.1 | 434.2 | 882.5 |
| `get` that finds a value | 430450 | 11.8 | 1.7 | 21.5 | 57.3 | 868.4 | 1310.7 | 3949.8 |
| `get` that finds none | 61566 | 3.8 | 2.6 | 3.7 | 26.1 | 58.4 | 884.7 | 1330.7 |
| scan of a prefix | 96024 | 143.6 | 24.1 | 770.0 | 1605.6 | 2424.8 | 4587.5 | 7286.0 |
| buffer the writes of a record | 300000 | 1.5 | 0.7 | 3.1 | 7.7 | 16.9 | 28.2 | 546.9 |
| commit | 297839 | 14.1 | 8.4 | 33.8 | 60.4 | 204.8 | 450.6 | 1927.8 |
| in it, `apply` of a record | 299992 | 13.4 | 7.8 | 31.7 | 58.4 | 196.6 | 442.4 | 1925.3 |
| in it, `apply` that ends a cycle | 8 | 248.0 | 237.6 | 283.5 | 283.5 | 283.5 | 283.5 | 283.5 |
| record, from arrival to commit | 300000 | 164.7 | 71.7 | 225.3 | 1900.5 | 4718.6 | 11010.0 | 19907.4 |
| transaction of 128, while filling | 35944 | 4782.9 | 2228.2 | 12845.1 | 20971.5 | 27263.0 | 33030.1 | 35488.0 |

Slowest transactions, in milliseconds, and the second they ended at: 10.5 at 0.5, 10.0 at 0.5, 9.3 at 0.4, 8.5 at 0.2, 8.0 at 0.8, 8.0 at 1.9, 7.9 at 13.0, 7.4 at 299.4, 7.1 at 0.7, 6.9 at 1.2.

| | fill | steady |
|---|---|---|
| seconds | 174.1 | 300.0 |
| received, keys and values | 3973 MiB | 261 MiB |
| written, as the program asked | 13414 MiB | 1085 MiB |
| written, as Linux sent to the disk | 13440 MiB | 1087 MiB |
| read from the disk | 407 MiB | 402 MiB |
| CPU seconds, all threads | 155.9 | 21.9 |
| slowest transaction, milliseconds | 35.5 | 10.5 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 12510 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.17 |
| files at the end | 256, 1021 MiB |
| memory at most | 273 MiB |
| calls of merge operators | 2838244 |
| read | 742528 found, 61566 missing, digest fe267ae81a8761cc |
| contents | 8151965 pairs, digest 7f8830936df0f116 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 479.8 s |
| of that, counted by Linux as waiting for a disk | 33.5 s |
| CPU time, all threads | 181.6 s |
| `nvme1n1`: read, written | 1167, 14798 MiB |
| speed, both ways | 35 MB/s |
| requests | 254 a second, 134 KiB each |
| busy | 15% of the time |
| queue depth while busy | 3.3 |
