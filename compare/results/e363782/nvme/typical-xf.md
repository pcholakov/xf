xf /mnt/nvme/xf-compare/store retained=200000 timeline=results-after/nvme/typical-xf.csv records=400000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 149.7 | 42.0 | 983.0 | 10223.6 | 70412.8 |
| begin | 200000 | 0.8 | 0.7 | 2.0 | 7.4 | 48.3 |
| `get` that finds a value | 573967 | 9.4 | 1.8 | 129.0 | 327.7 | 606.1 |
| `get` that finds none | 82025 | 20.0 | 15.4 | 155.6 | 368.6 | 559.9 |
| scan of a prefix | 127988 | 83.0 | 30.2 | 573.4 | 884.7 | 1354.0 |
| buffer the writes of a record | 400000 | 1.3 | 0.6 | 5.8 | 13.3 | 260.6 |
| commit | 200000 | 58.2 | 18.9 | 327.7 | 10223.6 | 70206.8 |
| in it, `apply` of a record | 399989 | 26.8 | 7.2 | 180.2 | 720.9 | 25889.0 |
| in it, `apply` that ends a cycle | 11 | 56004.3 | 56623.1 | 58809.7 | 58809.7 | 58809.7 |
| in it, `publish` | 11 | 10888.5 | 10747.9 | 12908.5 | 12908.5 | 12908.5 |

Slowest transactions, in milliseconds, and the second they ended at: 70.4 at 17.6, 69.1 at 4.6, 68.7 at 25.1, 67.3 at 15.1, 67.2 at 27.6, 67.0 at 20.2, 66.8 at 9.6, 65.6 at 7.0, 65.5 at 1.9, 65.3 at 22.5.

| | fill | steady |
|---|---|---|
| seconds | 123.2 | 30.3 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23587 MiB | 2276 MiB |
| written, as Linux sent to the disk | 23594 MiB | 2276 MiB |
| read from the disk | 2824 MiB | 2147 MiB |
| CPU seconds, all threads | 114.7 | 21.6 |
| slowest transaction, milliseconds | 68.2 | 70.4 |

| steady | |
|---|---|
| records a second, elapsed | 13217 |
| records a second, in the engine | 13361 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.54 |
| files at the end | 1765 MiB |
| memory at most | 297 MiB |
| calls of merge operators | 4885062 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 158.3 s |
| of that, counted by Linux as waiting for a disk | 12.0 s |
| CPU time, all threads | 140.1 s |
| `nvme2n1`: read, written | 6083, 26028 MiB |
| speed, both ways | 213 MB/s |
| requests | 2300 a second, 90 KiB each |
| busy | 12% of the time |
| queue depth while busy | 8.2 |
