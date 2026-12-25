xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-fast-a-5-files64.csv files=64 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12500 | 2727.4 | 2293.8 | 11796.5 | 19398.7 | 38155.9 |
| begin | 12500 | 2.6 | 1.4 | 3.0 | 393.2 | 1467.9 |
| `get` that finds a value | 573967 | 12.2 | 1.7 | 401.4 | 950.3 | 5812.3 |
| `get` that finds none | 82025 | 3.9 | 2.7 | 24.6 | 71.7 | 1737.2 |
| scan of a prefix | 127988 | 138.1 | 23.6 | 1638.4 | 2555.9 | 6719.1 |
| buffer the writes of a record | 400000 | 1.8 | 0.9 | 9.2 | 21.0 | 283.3 |
| commit | 12500 | 667.9 | 385.0 | 8650.8 | 12582.9 | 18714.8 |
| in it, `apply` of a record | 399989 | 20.3 | 7.9 | 56.3 | 1703.9 | 15408.8 |
| in it, `apply` that ends a cycle | 11 | 234.0 | 221.2 | 320.4 | 320.4 | 320.4 |

Slowest transactions, in milliseconds, and the second they ended at: 38.2 at 0.1, 31.2 at 0.2, 30.4 at 0.6, 28.4 at 0.1, 27.6 at 0.3, 27.3 at 0.7, 25.4 at 0.2, 24.2 at 1.0, 20.9 at 0.9, 20.3 at 1.3.

| | fill | steady |
|---|---|---|
| seconds | 170.6 | 34.4 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13414 MiB | 1487 MiB |
| written, as Linux sent to the disk | 13440 MiB | 1490 MiB |
| read from the disk | 407 MiB | 549 MiB |
| CPU seconds, all threads | 160.6 | 26.4 |
| slowest transaction, milliseconds | 35.0 | 38.2 |

| steady | |
|---|---|
| records a second, elapsed | 11615 |
| records a second, in the engine | 11733 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.28 |
| files at the end | 264, 1062 MiB |
| memory at most | 278 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 211.3 s |
| of that, counted by Linux as waiting for a disk | 30.5 s |
| CPU time, all threads | 191.6 s |
| `nvme1n1`: read, written | 1315, 15201 MiB |
| speed, both ways | 82 MB/s |
| requests | 623 a second, 129 KiB each |
| busy | 38% of the time |
| queue depth while busy | 3.2 |
