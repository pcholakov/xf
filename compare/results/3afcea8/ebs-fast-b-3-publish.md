xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-fast-b-3-publish.csv files=0 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12500 | 2827.2 | 2293.8 | 12320.8 | 19922.9 | 40571.1 |
| begin | 12500 | 2.5 | 1.4 | 3.4 | 368.6 | 1004.6 |
| `get` that finds a value | 573967 | 12.4 | 1.8 | 417.8 | 966.7 | 4780.2 |
| `get` that finds none | 82025 | 4.1 | 2.7 | 25.1 | 417.8 | 1594.3 |
| scan of a prefix | 127988 | 140.5 | 24.1 | 1671.2 | 2752.5 | 6622.7 |
| buffer the writes of a record | 400000 | 1.9 | 0.9 | 9.2 | 21.5 | 417.8 |
| commit | 12500 | 728.8 | 393.2 | 9437.2 | 13893.6 | 21252.3 |
| in it, `apply` of a record | 399989 | 22.2 | 8.1 | 62.5 | 2162.7 | 15207.0 |
| in it, `apply` that ends a cycle | 11 | 232.4 | 221.2 | 312.5 | 312.5 | 312.5 |

Slowest transactions, in milliseconds, and the second they ended at: 40.6 at 0.1, 36.3 at 0.2, 34.5 at 0.7, 31.3 at 0.3, 28.5 at 0.2, 27.1 at 0.7, 25.0 at 0.3, 24.8 at 0.2, 22.2 at 1.0, 21.7 at 20.1.

| | fill | steady |
|---|---|---|
| seconds | 177.6 | 35.7 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13414 MiB | 1487 MiB |
| written, as Linux sent to the disk | 13440 MiB | 1490 MiB |
| read from the disk | 416 MiB | 545 MiB |
| CPU seconds, all threads | 168.4 | 27.2 |
| slowest transaction, milliseconds | 35.6 | 40.6 |

| steady | |
|---|---|
| records a second, elapsed | 11206 |
| records a second, in the engine | 11319 |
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
| time | 221.1 s |
| of that, counted by Linux as waiting for a disk | 33.0 s |
| CPU time, all threads | 200.4 s |
| `nvme1n1`: read, written | 1340, 15201 MiB |
| speed, both ways | 78 MB/s |
| requests | 619 a second, 124 KiB each |
| busy | 37% of the time |
| queue depth while busy | 3.2 |
