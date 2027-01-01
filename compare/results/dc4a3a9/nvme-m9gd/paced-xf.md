filled
xf /nvme/scratch/bench/store retained=200000 records=400000 batch=32 rate=4000 helper=1 timeline=/nvme/scratch/results/paced-xf.csv

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 399741 | 22.2 | 8.2 | 33.8 | 221.2 | 335.9 | 671.7 | 1774.7 |
| begin | 399741 | 0.9 | 0.5 | 0.5 | 0.7 | 118.8 | 524.3 | 764.1 |
| `get` that finds a value | 573967 | 3.5 | 1.0 | 16.4 | 24.1 | 114.7 | 135.2 | 702.6 |
| `get` that finds none | 82025 | 2.0 | 1.8 | 2.6 | 4.1 | 23.6 | 47.1 | 128.1 |
| scan of a prefix | 127988 | 25.9 | 11.5 | 56.3 | 129.0 | 163.8 | 376.8 | 668.4 |
| buffer the writes of a record | 400000 | 0.5 | 0.2 | 0.9 | 2.1 | 5.0 | 7.9 | 88.7 |
| commit | 399741 | 7.2 | 5.8 | 11.8 | 15.6 | 21.5 | 475.1 | 1618.4 |
| in it, `apply` of a record | 399987 | 6.1 | 4.7 | 10.5 | 14.3 | 21.5 | 335.9 | 606.1 |
| in it, `apply` that ends a cycle | 13 | 147.4 | 147.5 | 155.6 | 163.8 | 163.8 | 163.8 | 163.8 |
| record, from arrival to commit | 400000 | 76.6 | 62.5 | 90.1 | 278.5 | 458.8 | 1343.5 | 3261.9 |
| transaction of 128, while filling | 35944 | 1565.3 | 901.1 | 3538.9 | 6815.7 | 8650.8 | 9961.5 | 10354.3 |

Slowest transactions, in milliseconds, and the second they ended at: 1.8 at 28.4, 1.6 at 28.4, 1.4 at 50.5, 1.3 at 28.4, 1.2 at 50.5, 1.1 at 72.6, 1.0 at 28.4, 0.9 at 72.6, 0.8 at 28.0, 0.8 at 72.2.

| | fill | steady |
|---|---|---|
| seconds | 57.5 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 11550 MiB | 1304 MiB |
| written, as Linux sent to the disk | 11555 MiB | 1304 MiB |
| read from the disk | 123 MiB | 253 MiB |
| CPU seconds, all threads | 76.6 | 15.0 |
| slowest transaction, milliseconds | 10.4 | 1.8 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 44993 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 3.75 |
| files at the end | 257, 1032 MiB |
| memory at most | 180 MiB |
| calls of merge operators | 2891163 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 160.0 s |
| of that, counted by Linux as waiting for a disk | 1.2 s |
| CPU time, all threads | 93.7 s |
| `nvme0n1`: read, written | 621, 13020 MiB |
| speed, both ways | 89 MB/s |
| requests | 951 a second, 92 KiB each |
| busy | 4% of the time |
| queue depth while busy | 5.6 |
