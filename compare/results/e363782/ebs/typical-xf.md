xf /mnt/ebs/xf-compare/store retained=200000 timeline=results-after/ebs/typical-xf.csv records=400000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 421.2 | 46.1 | 3997.7 | 16777.2 | 103213.8 |
| begin | 200000 | 0.9 | 0.7 | 2.6 | 10.2 | 92.1 |
| `get` that finds a value | 573967 | 19.6 | 1.9 | 786.4 | 1081.3 | 3484.8 |
| `get` that finds none | 82025 | 48.6 | 17.4 | 966.7 | 1376.3 | 3085.4 |
| scan of a prefix | 127988 | 374.5 | 43.0 | 2752.5 | 3801.1 | 10730.0 |
| buffer the writes of a record | 400000 | 1.5 | 0.8 | 6.8 | 18.9 | 301.8 |
| commit | 200000 | 101.3 | 22.0 | 1245.2 | 16515.1 | 103209.9 |
| in it, `apply` of a record | 399989 | 47.3 | 9.0 | 933.9 | 1900.5 | 38340.0 |
| in it, `apply` that ends a cycle | 11 | 75457.0 | 77594.6 | 77773.0 | 77773.0 | 77773.0 |
| in it, `publish` | 11 | 24267.8 | 24641.5 | 26700.2 | 26700.2 | 26700.2 |

Slowest transactions, in milliseconds, and the second they ended at: 103.2 at 14.7, 102.0 at 34.3, 102.0 at 68.6, 101.5 at 48.5, 100.5 at 41.4, 100.4 at 55.6, 100.2 at 5.9, 99.7 at 76.6, 98.4 at 27.1, 98.0 at 20.7.

| | fill | steady |
|---|---|---|
| seconds | 168.2 | 84.7 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23587 MiB | 2276 MiB |
| written, as Linux sent to the disk | 23594 MiB | 2276 MiB |
| read from the disk | 2830 MiB | 2133 MiB |
| CPU seconds, all threads | 119.8 | 26.5 |
| slowest transaction, milliseconds | 95.4 | 103.2 |

| steady | |
|---|---|
| records a second, elapsed | 4725 |
| records a second, in the engine | 4749 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.54 |
| files at the end | 1765 MiB |
| memory at most | 288 MiB |
| calls of merge operators | 4885062 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 265.1 s |
| of that, counted by Linux as waiting for a disk | 78.6 s |
| CPU time, all threads | 150.9 s |
| `nvme1n1`: read, written | 6076, 26030 MiB |
| speed, both ways | 127 MB/s |
| requests | 984 a second, 126 KiB each |
| busy | 42% of the time |
| queue depth while busy | 4.1 |
