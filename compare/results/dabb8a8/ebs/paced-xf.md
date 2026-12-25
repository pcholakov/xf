xf /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/paced-xf.csv records=400000 batch=32 rate=4000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12505 | 12772.3 | 11272.2 | 47185.9 | 88080.4 | 306821.7 |
| begin | 12505 | 6.4 | 6.0 | 13.8 | 39.9 | 321.3 |
| `get` that finds a value | 573967 | 33.0 | 2.8 | 917.5 | 1212.4 | 4363.3 |
| `get` that finds none | 82025 | 178.1 | 120.8 | 1032.2 | 1441.8 | 4058.5 |
| scan of a prefix | 127988 | 702.2 | 499.7 | 2293.8 | 3342.3 | 8210.8 |
| buffer the writes of a record | 400000 | 2.0 | 1.1 | 9.2 | 16.9 | 135.7 |
| commit | 12505 | 2829.8 | 1605.6 | 34603.0 | 77594.6 | 292774.9 |
| in it, `apply` of a record | 399989 | 80.8 | 32.8 | 884.7 | 1769.5 | 76876.4 |
| in it, `apply` that ends a cycle | 11 | 239568.2 | 234881.0 | 269567.0 | 269567.0 | 269567.0 |
| in it, `publish` | 11 | 22802.8 | 23068.7 | 24309.6 | 24309.6 | 24309.6 |
| record, from arrival to commit | 400000 | 28585132.6 | 28454158.3 | 60025571.7 | 60025571.7 | 60025571.7 |

Slowest transactions, in milliseconds, and the second they ended at: 306.8 at 49.9, 289.9 at 116.3, 289.2 at 103.4, 283.3 at 130.0, 276.7 at 11.7, 272.4 at 25.0, 261.6 at 77.3, 257.4 at 36.9, 256.7 at 89.8, 247.7 at 145.5.

| | fill | steady |
|---|---|---|
| seconds | 407.5 | 160.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23487 MiB | 2365 MiB |
| written, as Linux sent to the disk | 23494 MiB | 2366 MiB |
| read from the disk | 3153 MiB | 2385 MiB |
| CPU seconds, all threads | 360.9 | 101.1 |
| slowest transaction, milliseconds | 284.4 | 306.8 |

| steady | |
|---|---|
| records a second, elapsed | 2500 |
| records a second, in the engine | 2504 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.80 |
| files at the end | 1755 MiB |
| memory at most | 391 MiB |
| calls of merge operators | 5042548 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 582.2 s |
| of that, counted by Linux as waiting for a disk | 77.6 s |
| CPU time, all threads | 469.6 s |
| `nvme1n1`: read, written | 6596, 26019 MiB |
| speed, both ways | 59 MB/s |
| requests | 469 a second, 122 KiB each |
| busy | 21% of the time |
| queue depth while busy | 3.8 |
