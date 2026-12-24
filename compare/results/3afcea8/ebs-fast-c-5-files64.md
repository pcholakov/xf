xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-fast-c-5-files64.csv files=64 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12500 | 2755.9 | 2228.2 | 11796.5 | 20971.5 | 41416.1 |
| begin | 12500 | 2.3 | 1.4 | 2.8 | 368.6 | 1317.5 |
| `get` that finds a value | 573967 | 12.1 | 1.7 | 64.5 | 983.0 | 4175.0 |
| `get` that finds none | 82025 | 4.0 | 2.6 | 25.1 | 112.6 | 3918.8 |
| scan of a prefix | 127988 | 141.6 | 23.6 | 1671.2 | 2687.0 | 10076.0 |
| buffer the writes of a record | 400000 | 1.8 | 0.9 | 9.5 | 21.5 | 130.7 |
| commit | 12500 | 661.4 | 385.0 | 8650.8 | 12845.1 | 19763.8 |
| in it, `apply` of a record | 399989 | 20.1 | 7.9 | 57.3 | 1638.4 | 14854.1 |
| in it, `apply` that ends a cycle | 11 | 270.4 | 241.7 | 590.5 | 590.5 | 590.5 |

Slowest transactions, in milliseconds, and the second they ended at: 41.4 at 0.1, 33.0 at 0.7, 32.0 at 0.3, 31.2 at 0.2, 29.1 at 0.7, 25.9 at 0.2, 23.8 at 0.2, 23.3 at 0.3, 22.4 at 0.4, 22.2 at 1.3.

| | fill | steady |
|---|---|---|
| seconds | 172.4 | 34.8 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13414 MiB | 1487 MiB |
| written, as Linux sent to the disk | 13440 MiB | 1490 MiB |
| read from the disk | 407 MiB | 544 MiB |
| CPU seconds, all threads | 162.6 | 26.6 |
| slowest transaction, milliseconds | 33.8 | 41.4 |

| steady | |
|---|---|
| records a second, elapsed | 11493 |
| records a second, in the engine | 11611 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.28 |
| files at the end | 264, 1062 MiB |
| memory at most | 274 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 213.4 s |
| of that, counted by Linux as waiting for a disk | 30.0 s |
| CPU time, all threads | 193.7 s |
| `nvme1n1`: read, written | 1314, 15201 MiB |
| speed, both ways | 81 MB/s |
| requests | 615 a second, 129 KiB each |
| busy | 38% of the time |
| queue depth while busy | 3.2 |
