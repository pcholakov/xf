xf /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/hard-slow-paced-xf.csv helper=1 records=400000 batch=32 rate=1000 records=100000 random=100

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 90499 | 241.4 | 33.8 | 4063.2 | 6422.5 | 24770.2 |
| begin | 90499 | 3.7 | 3.8 | 4.4 | 10.2 | 2477.0 |
| `get` that finds a value | 143465 | 52.8 | 6.1 | 1032.2 | 1343.5 | 2737.2 |
| `get` that finds none | 20536 | 8.8 | 4.1 | 37.9 | 999.4 | 1495.8 |
| scan of a prefix | 32020 | 356.6 | 32.8 | 2293.8 | 3276.8 | 4198.1 |
| buffer the writes of a record | 100000 | 2.2 | 1.6 | 6.9 | 11.0 | 219.2 |
| commit | 90499 | 23.4 | 17.9 | 75.8 | 311.3 | 1926.4 |
| in it, `apply` of a record | 99997 | 20.0 | 15.4 | 59.4 | 249.9 | 1923.7 |
| in it, `apply` that ends a cycle | 3 | 241.2 | 237.6 | 273.9 | 273.9 | 273.9 |
| record, from arrival to commit | 100000 | 635.7 | 104.4 | 6815.7 | 22544.4 | 42026.3 |

Slowest transactions, in milliseconds, and the second they ended at: 24.8 at 0.3, 22.5 at 1.9, 20.2 at 1.9, 17.7 at 0.2, 17.6 at 0.3, 17.5 at 0.3, 17.4 at 0.5, 14.7 at 0.2, 13.9 at 0.4, 13.8 at 0.5.

| | fill | steady |
|---|---|---|
| seconds | 194.8 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 22559 MiB | 780 MiB |
| written, as Linux sent to the disk | 22603 MiB | 781 MiB |
| read from the disk | 2744 MiB | 575 MiB |
| CPU seconds, all threads | 126.5 | 9.8 |
| slowest transaction, milliseconds | 49.7 | 24.8 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 4577 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 8.98 |
| files at the end | 249, 1701 MiB |
| memory at most | 271 MiB |
| calls of merge operators | 2672749 |
| read | 247523 found, 20536 missing, digest 1ddc1e529588b6a2 |
| contents | 8148888 pairs, digest 1f973a000cf7928a |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 308.4 s |
| of that, counted by Linux as waiting for a disk | 53.5 s |
| CPU time, all threads | 141.2 s |
| `nvme1n1`: read, written | 4460, 23763 MiB |
| speed, both ways | 96 MB/s |
| requests | 737 a second, 127 KiB each |
| busy | 41% of the time |
| queue depth while busy | 3.4 |
