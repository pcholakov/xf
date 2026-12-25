xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-4000-a-3-publish.csv files=0 rate=4000 records=240000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 225923 | 56.1 | 15.4 | 819.2 | 1638.4 | 5516.3 |
| begin | 225923 | 1.3 | 0.8 | 1.4 | 225.3 | 3171.2 |
| `get` that finds a value | 344344 | 7.4 | 2.0 | 104.4 | 409.6 | 3050.2 |
| `get` that finds none | 49267 | 3.4 | 2.7 | 24.1 | 49.2 | 495.2 |
| scan of a prefix | 76824 | 75.8 | 26.1 | 688.1 | 983.0 | 3702.3 |
| buffer the writes of a record | 240000 | 1.4 | 0.7 | 6.8 | 9.0 | 141.8 |
| commit | 225923 | 15.5 | 10.0 | 71.7 | 180.2 | 3950.2 |
| in it, `apply` of a record | 239993 | 13.9 | 9.0 | 56.3 | 217.1 | 1990.2 |
| in it, `apply` that ends a cycle | 7 | 241.1 | 237.6 | 287.8 | 287.8 | 287.8 |
| record, from arrival to commit | 240000 | 165.1 | 73.7 | 1507.3 | 4325.4 | 9422.5 |

Slowest transactions, in milliseconds, and the second they ended at: 5.5 at 0.1, 4.7 at 24.0, 4.6 at 16.0, 4.3 at 49.4, 4.2 at 0.6, 4.2 at 0.1, 4.1 at 0.1, 3.9 at 0.1, 3.9 at 7.1, 3.9 at 0.2.

| | fill | steady |
|---|---|---|
| seconds | 123.6 | 60.0 |
| received, keys and values | 3973 MiB | 209 MiB |
| written, as the program asked | 13414 MiB | 968 MiB |
| written, as Linux sent to the disk | 13440 MiB | 970 MiB |
| read from the disk | 420 MiB | 354 MiB |
| CPU seconds, all threads | 161.8 | 18.6 |
| slowest transaction, milliseconds | 22.1 | 5.5 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 18927 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.65 |
| files at the end | 252, 994 MiB |
| memory at most | 273 MiB |
| calls of merge operators | 2774385 |
| read | 594008 found, 49267 missing, digest 7717e2f24439b960 |
| contents | 8151040 pairs, digest 83d445e5d4686f12 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 188.9 s |
| of that, counted by Linux as waiting for a disk | 4.7 s |
| CPU time, all threads | 185.1 s |
| `nvme2n1`: read, written | 1133, 14672 MiB |
| speed, both ways | 88 MB/s |
| requests | 956 a second, 90 KiB each |
| busy | 6% of the time |
| queue depth while busy | 3.9 |
