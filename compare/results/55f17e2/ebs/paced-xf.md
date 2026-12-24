xf /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/paced-xf.csv helper=1 records=400000 batch=32 rate=4000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 338262 | 82.4 | 12.3 | 1605.6 | 3538.9 | 33582.5 |
| begin | 338262 | 1.1 | 0.7 | 1.2 | 159.7 | 2719.4 |
| `get` that finds a value | 573967 | 10.8 | 1.6 | 52.2 | 868.4 | 2981.5 |
| `get` that finds none | 82025 | 3.3 | 2.2 | 19.5 | 245.8 | 1290.8 |
| scan of a prefix | 127988 | 124.6 | 17.4 | 1572.9 | 2359.3 | 4271.1 |
| buffer the writes of a record | 400000 | 1.2 | 0.6 | 6.0 | 8.7 | 248.5 |
| commit | 338262 | 13.7 | 7.8 | 81.9 | 286.7 | 2978.1 |
| in it, `apply` of a record | 399989 | 10.9 | 6.9 | 42.0 | 176.1 | 1963.2 |
| in it, `apply` that ends a cycle | 11 | 210.1 | 188.4 | 294.2 | 294.2 | 294.2 |
| record, from arrival to commit | 400000 | 2090.7 | 71.7 | 88080.4 | 184549.4 | 206477.5 |

Slowest transactions, in milliseconds, and the second they ended at: 33.6 at 0.6, 33.5 at 0.3, 32.4 at 0.1, 29.3 at 0.2, 27.3 at 0.1, 26.7 at 0.1, 24.8 at 0.6, 20.9 at 0.2, 18.4 at 0.7, 17.4 at 0.7.

| | fill | steady |
|---|---|---|
| seconds | 163.1 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13414 MiB | 1487 MiB |
| written, as Linux sent to the disk | 13440 MiB | 1490 MiB |
| read from the disk | 422 MiB | 548 MiB |
| CPU seconds, all threads | 145.3 | 24.7 |
| slowest transaction, milliseconds | 33.9 | 33.6 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 14348 |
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
| time | 270.0 s |
| of that, counted by Linux as waiting for a disk | 33.3 s |
| CPU time, all threads | 174.1 s |
| `nvme1n1`: read, written | 1349, 15208 MiB |
| speed, both ways | 64 MB/s |
| requests | 509 a second, 123 KiB each |
| busy | 30% of the time |
| queue depth while busy | 3.2 |
