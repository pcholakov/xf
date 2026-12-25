xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-4000-a-3-publish.csv files=0 rate=4000 records=240000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 193433 | 101.8 | 14.6 | 1835.0 | 5636.1 | 35692.0 |
| begin | 193433 | 1.3 | 0.8 | 1.4 | 225.3 | 2865.0 |
| `get` that finds a value | 344344 | 12.1 | 1.9 | 58.4 | 966.7 | 4564.5 |
| `get` that finds none | 49267 | 3.7 | 2.6 | 23.0 | 52.2 | 1141.1 |
| scan of a prefix | 76824 | 148.9 | 24.6 | 1736.7 | 2883.6 | 7721.5 |
| buffer the writes of a record | 240000 | 1.4 | 0.7 | 7.0 | 12.0 | 304.6 |
| commit | 193433 | 17.2 | 9.7 | 116.7 | 442.4 | 2731.2 |
| in it, `apply` of a record | 239993 | 13.1 | 8.4 | 53.2 | 200.7 | 1970.2 |
| in it, `apply` that ends a cycle | 7 | 232.0 | 213.0 | 319.2 | 319.2 | 319.2 |
| record, from arrival to commit | 240000 | 4105.2 | 77.8 | 150994.9 | 205520.9 | 222791.0 |

Slowest transactions, in milliseconds, and the second they ended at: 35.7 at 0.7, 33.9 at 0.3, 28.9 at 0.1, 27.6 at 0.2, 24.3 at 0.1, 23.8 at 0.1, 21.4 at 0.6, 20.9 at 1.4, 20.1 at 1.6, 19.8 at 0.7.

| | fill | steady |
|---|---|---|
| seconds | 175.7 | 60.0 |
| received, keys and values | 3973 MiB | 209 MiB |
| written, as the program asked | 13414 MiB | 968 MiB |
| written, as Linux sent to the disk | 13440 MiB | 970 MiB |
| read from the disk | 415 MiB | 352 MiB |
| CPU seconds, all threads | 164.8 | 18.1 |
| slowest transaction, milliseconds | 34.4 | 35.7 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 12186 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.65 |
| files at the end | 252, 994 MiB |
| memory at most | 272 MiB |
| calls of merge operators | 2774385 |
| read | 594008 found, 49267 missing, digest 7717e2f24439b960 |
| contents | 8151040 pairs, digest 83d445e5d4686f12 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 243.2 s |
| of that, counted by Linux as waiting for a disk | 29.5 s |
| CPU time, all threads | 187.7 s |
| `nvme1n1`: read, written | 1123, 14673 MiB |
| speed, both ways | 68 MB/s |
| requests | 505 a second, 132 KiB each |
| busy | 30% of the time |
| queue depth while busy | 3.3 |
