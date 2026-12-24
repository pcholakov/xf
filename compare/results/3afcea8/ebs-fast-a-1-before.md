xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-fast-a-1-before.csv records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12500 | 2654.5 | 1998.8 | 8257.5 | 25690.1 | 562891.5 |
| begin | 12500 | 2.4 | 1.4 | 2.2 | 335.9 | 3146.7 |
| `get` that finds a value | 573967 | 11.2 | 1.6 | 50.2 | 950.3 | 3753.3 |
| `get` that finds none | 82025 | 3.6 | 2.5 | 24.1 | 53.2 | 3194.2 |
| scan of a prefix | 127988 | 134.6 | 19.5 | 1605.6 | 2490.4 | 7441.5 |
| buffer the writes of a record | 400000 | 1.9 | 0.9 | 9.5 | 21.0 | 77.8 |
| commit | 12500 | 675.4 | 344.1 | 852.0 | 24117.2 | 562723.9 |
| in it, `apply` of a record | 399989 | 20.2 | 6.9 | 44.0 | 213.0 | 562316.8 |
| in it, `apply` that ends a cycle | 11 | 218.4 | 196.6 | 329.2 | 329.2 | 329.2 |
| in it, `publish` | 11 | 17322.3 | 17825.8 | 18858.7 | 18858.7 | 18858.7 |

Slowest transactions, in milliseconds, and the second they ended at: 562.9 at 10.7, 519.8 at 18.9, 504.3 at 30.0, 495.8 at 21.9, 347.1 at 27.2, 326.7 at 15.9, 314.5 at 32.5, 238.8 at 7.7, 140.0 at 13.3, 106.8 at 4.7.

| | fill | steady |
|---|---|---|
| seconds | 169.2 | 33.5 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13773 MiB | 1556 MiB |
| written, as Linux sent to the disk | 13799 MiB | 1559 MiB |
| read from the disk | 320 MiB | 504 MiB |
| CPU seconds, all threads | 148.9 | 26.0 |
| slowest transaction, milliseconds | 1906.5 | 562.9 |

| steady | |
|---|---|
| records a second, elapsed | 11940 |
| records a second, in the engine | 12055 |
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
| time | 209.9 s |
| of that, counted by Linux as waiting for a disk | 34.8 s |
| CPU time, all threads | 179.5 s |
| `nvme1n1`: read, written | 1190, 15638 MiB |
| speed, both ways | 84 MB/s |
| requests | 639 a second, 129 KiB each |
| busy | 38% of the time |
| queue depth while busy | 3.2 |
