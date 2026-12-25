xf /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/busy-xf.csv records=400000 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 2153.5 | 1376.3 | 8126.5 | 39845.9 | 258056.6 |
| begin | 50000 | 2.1 | 2.0 | 4.7 | 14.1 | 154.1 |
| `get` that finds a value | 573967 | 23.3 | 2.6 | 233.5 | 475.1 | 906.0 |
| `get` that finds none | 82025 | 141.7 | 122.9 | 368.6 | 483.3 | 834.8 |
| scan of a prefix | 127988 | 420.7 | 409.6 | 868.4 | 1081.3 | 1630.5 |
| buffer the writes of a record | 400000 | 1.7 | 0.9 | 7.2 | 13.8 | 86.6 |
| commit | 50000 | 561.3 | 319.5 | 1179.6 | 37748.7 | 257879.3 |
| in it, `apply` of a record | 399989 | 63.5 | 32.8 | 270.3 | 917.5 | 63734.2 |
| in it, `apply` that ends a cycle | 11 | 215722.5 | 209715.2 | 248354.4 | 248354.4 | 248354.4 |
| in it, `publish` | 11 | 10346.8 | 11010.0 | 12332.0 | 12332.0 | 12332.0 |

Slowest transactions, in milliseconds, and the second they ended at: 258.1 at 71.4, 253.9 at 80.4, 251.7 at 34.1, 227.1 at 16.3, 226.0 at 89.4, 221.3 at 53.0, 221.2 at 7.3, 220.4 at 24.9, 210.8 at 43.2, 209.4 at 61.8.

| | fill | steady |
|---|---|---|
| seconds | 366.1 | 108.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23487 MiB | 2365 MiB |
| written, as Linux sent to the disk | 23494 MiB | 2366 MiB |
| read from the disk | 3157 MiB | 2505 MiB |
| CPU seconds, all threads | 357.1 | 97.8 |
| slowest transaction, milliseconds | 245.8 | 258.1 |

| steady | |
|---|---|
| records a second, elapsed | 3702 |
| records a second, in the engine | 3715 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.80 |
| files at the end | 1755 MiB |
| memory at most | 390 MiB |
| calls of merge operators | 4950478 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 482.2 s |
| of that, counted by Linux as waiting for a disk | 15.6 s |
| CPU time, all threads | 462.1 s |
| `nvme2n1`: read, written | 6714, 26018 MiB |
| speed, both ways | 71 MB/s |
| requests | 788 a second, 88 KiB each |
| busy | 5% of the time |
| queue depth while busy | 7.2 |
