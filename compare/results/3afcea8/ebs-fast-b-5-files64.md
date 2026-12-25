xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-fast-b-5-files64.csv files=64 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12500 | 2738.7 | 2228.2 | 12058.6 | 20447.2 | 38648.0 |
| begin | 12500 | 2.5 | 1.4 | 3.0 | 393.2 | 1345.4 |
| `get` that finds a value | 573967 | 12.1 | 1.7 | 344.1 | 950.3 | 5000.9 |
| `get` that finds none | 82025 | 3.9 | 2.6 | 24.6 | 63.5 | 1201.1 |
| scan of a prefix | 127988 | 137.6 | 24.1 | 1638.4 | 2687.0 | 7663.3 |
| buffer the writes of a record | 400000 | 1.9 | 0.9 | 9.5 | 21.0 | 94.2 |
| commit | 12500 | 686.1 | 385.0 | 8912.9 | 13107.2 | 20875.2 |
| in it, `apply` of a record | 399989 | 20.9 | 8.1 | 59.4 | 1736.7 | 17159.7 |
| in it, `apply` that ends a cycle | 11 | 264.2 | 241.7 | 688.0 | 688.0 | 688.0 |

Slowest transactions, in milliseconds, and the second they ended at: 38.6 at 0.1, 37.5 at 0.2, 28.3 at 0.1, 27.5 at 0.6, 26.8 at 0.3, 23.6 at 0.9, 23.5 at 0.6, 22.4 at 0.8, 22.2 at 0.2, 21.3 at 19.5.

| | fill | steady |
|---|---|---|
| seconds | 173.2 | 34.6 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13414 MiB | 1487 MiB |
| written, as Linux sent to the disk | 13440 MiB | 1490 MiB |
| read from the disk | 407 MiB | 548 MiB |
| CPU seconds, all threads | 165.2 | 26.7 |
| slowest transaction, milliseconds | 35.2 | 38.6 |

| steady | |
|---|---|
| records a second, elapsed | 11565 |
| records a second, in the engine | 11684 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.28 |
| files at the end | 264, 1062 MiB |
| memory at most | 273 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 214.1 s |
| of that, counted by Linux as waiting for a disk | 29.7 s |
| CPU time, all threads | 196.4 s |
| `nvme1n1`: read, written | 1316, 15201 MiB |
| speed, both ways | 81 MB/s |
| requests | 614 a second, 129 KiB each |
| busy | 37% of the time |
| queue depth while busy | 3.2 |
