xf /mnt/nvme/xf-pauses/store retained=200000 helper=1 timeline=results/nvme-fast-helper1.csv batch=32 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12500 | 1832.5 | 1638.4 | 5505.0 | 12320.8 | 20144.5 |
| begin | 12500 | 1.3 | 1.0 | 1.9 | 92.2 | 711.8 |
| `get` that finds a value | 573967 | 6.1 | 1.4 | 116.7 | 368.6 | 5096.7 |
| `get` that finds none | 82025 | 20.2 | 16.4 | 147.5 | 393.2 | 5418.9 |
| scan of a prefix | 127988 | 101.9 | 33.8 | 737.3 | 1146.9 | 7800.1 |
| buffer the writes of a record | 400000 | 1.5 | 0.8 | 7.6 | 15.6 | 91.1 |
| commit | 12500 | 325.7 | 286.7 | 737.3 | 5505.0 | 18828.0 |
| in it, `apply` of a record | 399989 | 9.7 | 5.9 | 37.9 | 192.5 | 4583.1 |
| in it, `apply` that ends a cycle | 11 | 188.5 | 180.2 | 229.9 | 229.9 | 229.9 |
| in it, `publish` | 11 | 3163.5 | 3276.8 | 3857.6 | 3857.6 | 3857.6 |

Slowest transactions, in milliseconds, and the second they ended at: 20.1 at 8.0, 20.1 at 2.0, 15.7 at 9.8, 15.4 at 5.9, 15.2 at 17.5, 14.9 at 6.0, 14.1 at 4.0, 13.5 at 7.9, 12.8 at 11.8, 12.6 at 15.6.

| | fill | steady |
|---|---|---|
| seconds | 79.0 | 23.2 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23286 MiB | 2583 MiB |
| written, as Linux sent to the disk | 23330 MiB | 2588 MiB |
| read from the disk | 2253 MiB | 2298 MiB |
| CPU seconds, all threads | 99.7 | 19.5 |
| slowest transaction, milliseconds | 625.9 | 20.1 |

| steady | |
|---|---|
| records a second, elapsed | 17265 |
| records a second, in the engine | 17463 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.44 |
| files at the end | 261, 1789 MiB |
| memory at most | 256 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 107.4 s |
| of that, counted by Linux as waiting for a disk | 7.9 s |
| CPU time, all threads | 123.3 s |
| `nvme2n1`: read, written | 5668, 26319 MiB |
| speed, both ways | 312 MB/s |
| requests | 3803 a second, 80 KiB each |
| busy | 21% of the time |
| queue depth while busy | 3.9 |
