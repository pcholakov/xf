xf /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/follower-xf.csv records=400000 batch=128

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3125 | 33096.3 | 30408.7 | 77594.6 | 264241.2 | 303423.0 |
| begin | 3125 | 22.6 | 20.0 | 100.4 | 352.3 | 575.0 |
| `get` that finds a value | 573967 | 19.7 | 2.2 | 225.3 | 475.1 | 845.4 |
| `get` that finds none | 82025 | 136.5 | 118.8 | 352.3 | 491.5 | 858.6 |
| scan of a prefix | 127988 | 414.0 | 409.6 | 868.4 | 1114.1 | 1722.1 |
| buffer the writes of a record | 400000 | 2.0 | 1.0 | 9.7 | 14.6 | 174.1 |
| commit | 3125 | 8649.6 | 5111.8 | 50331.6 | 251658.2 | 276176.5 |
| in it, `apply` of a record | 399989 | 61.1 | 31.2 | 270.3 | 655.4 | 57891.1 |
| in it, `apply` that ends a cycle | 11 | 211138.7 | 213909.5 | 242653.7 | 242653.7 | 242653.7 |
| in it, `publish` | 11 | 10422.5 | 10747.9 | 12588.0 | 12588.0 | 12588.0 |

Slowest transactions, in milliseconds, and the second they ended at: 303.4 at 7.1, 277.4 at 77.2, 266.8 at 68.6, 263.5 at 32.8, 241.5 at 85.7, 238.8 at 15.8, 235.2 at 24.0, 233.4 at 59.4, 232.5 at 50.9, 220.8 at 94.5.

| | fill | steady |
|---|---|---|
| seconds | 365.8 | 103.6 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23487 MiB | 2365 MiB |
| written, as Linux sent to the disk | 23494 MiB | 2366 MiB |
| read from the disk | 3176 MiB | 2439 MiB |
| CPU seconds, all threads | 356.9 | 93.5 |
| slowest transaction, milliseconds | 246.9 | 303.4 |

| steady | |
|---|---|
| records a second, elapsed | 3860 |
| records a second, in the engine | 3867 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.80 |
| files at the end | 1755 MiB |
| memory at most | 397 MiB |
| calls of merge operators | 5085276 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 477.6 s |
| of that, counted by Linux as waiting for a disk | 15.7 s |
| CPU time, all threads | 457.6 s |
| `nvme2n1`: read, written | 6662, 26019 MiB |
| speed, both ways | 72 MB/s |
| requests | 790 a second, 89 KiB each |
| busy | 5% of the time |
| queue depth while busy | 7.2 |
