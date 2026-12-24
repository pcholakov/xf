xf /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/typical-xf.csv records=400000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 537.9 | 163.8 | 3211.3 | 19922.9 | 252059.7 |
| begin | 200000 | 1.0 | 0.8 | 2.7 | 10.0 | 305.1 |
| `get` that finds a value | 573967 | 23.6 | 2.6 | 229.4 | 466.9 | 938.5 |
| `get` that finds none | 82025 | 140.2 | 122.9 | 360.4 | 483.3 | 847.0 |
| scan of a prefix | 127988 | 420.3 | 417.8 | 868.4 | 1048.6 | 1624.4 |
| buffer the writes of a record | 400000 | 1.4 | 0.8 | 6.4 | 13.1 | 33.1 |
| commit | 200000 | 139.7 | 73.7 | 401.4 | 19398.7 | 250659.6 |
| in it, `apply` of a record | 399989 | 63.1 | 32.8 | 262.1 | 950.3 | 67472.2 |
| in it, `apply` that ends a cycle | 11 | 212453.0 | 209715.2 | 241398.2 | 241398.2 | 241398.2 |
| in it, `publish` | 11 | 10003.3 | 9961.5 | 11490.2 | 11490.2 | 11490.2 |

Slowest transactions, in milliseconds, and the second they ended at: 252.1 at 34.2, 249.5 at 80.4, 249.2 at 71.4, 224.7 at 16.4, 222.9 at 89.4, 220.1 at 7.4, 218.4 at 53.0, 216.3 at 25.0, 205.8 at 61.8, 201.3 at 43.3.

| | fill | steady |
|---|---|---|
| seconds | 362.9 | 108.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23487 MiB | 2365 MiB |
| written, as Linux sent to the disk | 23494 MiB | 2366 MiB |
| read from the disk | 3177 MiB | 2463 MiB |
| CPU seconds, all threads | 354.0 | 97.9 |
| slowest transaction, milliseconds | 245.4 | 252.1 |

| steady | |
|---|---|
| records a second, elapsed | 3705 |
| records a second, in the engine | 3718 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.80 |
| files at the end | 1755 MiB |
| memory at most | 397 MiB |
| calls of merge operators | 4880933 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 479.0 s |
| of that, counted by Linux as waiting for a disk | 15.9 s |
| CPU time, all threads | 459.0 s |
| `nvme2n1`: read, written | 6698, 26018 MiB |
| speed, both ways | 72 MB/s |
| requests | 791 a second, 88 KiB each |
| busy | 5% of the time |
| queue depth while busy | 7.3 |
