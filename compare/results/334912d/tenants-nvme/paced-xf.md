xf /mnt/nvme/xf-together/store retained=200000 timeline=results/paced-xf.csv batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 99836 | 90.9 | 36.9 | 688.1 | 2064.4 | 5974.9 |
| begin | 99836 | 3.1 | 3.8 | 4.1 | 4.9 | 35.3 |
| `get` that finds a value | 143465 | 10.1 | 6.3 | 129.0 | 327.7 | 644.1 |
| `get` that finds none | 20536 | 5.1 | 4.0 | 37.9 | 61.4 | 318.9 |
| scan of a prefix | 32020 | 63.1 | 24.1 | 417.8 | 770.0 | 1179.7 |
| buffer the writes of a record | 100000 | 2.2 | 1.6 | 6.1 | 9.0 | 175.1 |
| commit | 99836 | 49.7 | 23.0 | 303.1 | 1900.5 | 4293.8 |
| in it, `apply` of a record | 99997 | 48.3 | 21.5 | 294.9 | 1835.0 | 4290.8 |
| in it, `apply` that ends a cycle | 3 | 896.2 | 655.4 | 1448.6 | 1448.6 | 1448.6 |
| in it, `publish` | 3 | 1934.5 | 1835.0 | 2203.4 | 2203.4 | 2203.4 |
| record, from arrival to commit | 100000 | 160.7 | 104.4 | 884.7 | 2490.4 | 8025.1 |

Slowest transactions, in milliseconds, and the second they ended at: 6.0 at 0.2, 4.3 at 74.2, 4.0 at 79.7, 4.0 at 69.5, 4.0 at 29.1, 3.8 at 62.9, 3.7 at 37.1, 3.7 at 1.7, 3.7 at 30.0, 3.6 at 42.7.

| | fill | steady |
|---|---|---|
| seconds | 143.1 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 13450 MiB | 355 MiB |
| written, as Linux sent to the disk | 13476 MiB | 355 MiB |
| read from the disk | 402 MiB | 174 MiB |
| CPU seconds, all threads | 134.4 | 9.2 |
| slowest transaction, milliseconds | 35.5 | 6.0 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 11025 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.08 |
| files at the end | 230, 913 MiB |
| memory at most | 266 MiB |
| calls of merge operators | 2672546 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 247.3 s |
| of that, counted by Linux as waiting for a disk | 5.1 s |
| CPU time, all threads | 147.5 s |
| `nvme2n1`: read, written | 902, 14085 MiB |
| speed, both ways | 64 MB/s |
| requests | 664 a second, 93 KiB each |
| busy | 3% of the time |
| queue depth while busy | 5.9 |
