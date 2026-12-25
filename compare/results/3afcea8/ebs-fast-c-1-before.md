xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-fast-c-1-before.csv records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12500 | 2677.7 | 2031.6 | 8257.5 | 29884.4 | 537263.8 |
| begin | 12500 | 2.3 | 1.3 | 2.3 | 352.3 | 1289.9 |
| `get` that finds a value | 573967 | 11.2 | 1.7 | 51.2 | 917.5 | 4616.0 |
| `get` that finds none | 82025 | 3.7 | 2.6 | 24.1 | 53.2 | 1160.1 |
| scan of a prefix | 127988 | 135.3 | 20.5 | 1605.6 | 2490.4 | 6769.0 |
| buffer the writes of a record | 400000 | 1.9 | 0.9 | 9.5 | 21.5 | 42.4 |
| commit | 12500 | 691.7 | 360.4 | 966.7 | 26738.7 | 536849.0 |
| in it, `apply` of a record | 399989 | 20.6 | 7.4 | 48.1 | 221.2 | 536485.3 |
| in it, `apply` that ends a cycle | 11 | 225.9 | 208.9 | 318.5 | 318.5 | 318.5 |
| in it, `publish` | 11 | 17844.6 | 18350.1 | 18794.1 | 18794.1 | 18794.1 |

Slowest transactions, in milliseconds, and the second they ended at: 537.3 at 19.2, 531.4 at 10.7, 508.4 at 22.1, 498.2 at 30.3, 325.2 at 16.2, 311.2 at 32.8, 298.7 at 27.5, 250.3 at 7.7, 137.6 at 13.4, 84.4 at 4.6.

| | fill | steady |
|---|---|---|
| seconds | 176.0 | 33.8 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13773 MiB | 1556 MiB |
| written, as Linux sent to the disk | 13799 MiB | 1559 MiB |
| read from the disk | 322 MiB | 499 MiB |
| CPU seconds, all threads | 157.1 | 26.5 |
| slowest transaction, milliseconds | 1934.1 | 537.3 |

| steady | |
|---|---|
| records a second, elapsed | 11832 |
| records a second, in the engine | 11951 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.48 |
| files at the end | 261, 1051 MiB |
| memory at most | 277 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 217.0 s |
| of that, counted by Linux as waiting for a disk | 34.0 s |
| CPU time, all threads | 188.3 s |
| `nvme1n1`: read, written | 1187, 15637 MiB |
| speed, both ways | 81 MB/s |
| requests | 618 a second, 129 KiB each |
| busy | 37% of the time |
| queue depth while busy | 3.2 |
