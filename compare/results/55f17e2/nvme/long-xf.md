xf /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/long-xf.csv helper=1 records=8000000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4000000 | 90.7 | 26.6 | 933.9 | 2162.7 | 6497.4 |
| begin | 4000000 | 0.8 | 0.5 | 1.8 | 16.4 | 3913.1 |
| `get` that finds a value | 11506971 | 5.6 | 1.4 | 47.1 | 376.8 | 3794.8 |
| `get` that finds none | 1613036 | 3.3 | 2.0 | 23.6 | 327.7 | 1223.9 |
| scan of a prefix | 2560008 | 59.1 | 16.4 | 557.1 | 917.5 | 5152.7 |
| buffer the writes of a record | 8000000 | 1.2 | 0.6 | 5.8 | 14.8 | 327.4 |
| commit | 4000000 | 32.3 | 18.4 | 458.8 | 1998.8 | 6483.2 |
| in it, `apply` of a record | 7999764 | 15.6 | 6.4 | 59.4 | 1212.4 | 6462.1 |
| in it, `apply` that ends a cycle | 236 | 249.6 | 208.9 | 573.4 | 713.5 | 713.5 |

Slowest transactions, in milliseconds, and the second they ended at: 6.5 at 75.5, 6.1 at 334.3, 6.0 at 98.3, 5.9 at 81.6, 5.9 at 6.6, 5.8 at 145.9, 5.8 at 261.3, 5.8 at 325.7, 5.8 at 71.2, 5.8 at 165.9.

| | fill | steady |
|---|---|---|
| seconds | 107.2 | 370.2 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 13414 MiB | 29506 MiB |
| written, as Linux sent to the disk | 13440 MiB | 29563 MiB |
| read from the disk | 420 MiB | 15627 MiB |
| CPU seconds, all threads | 139.1 | 454.1 |
| slowest transaction, milliseconds | 19.8 | 6.5 |

| steady | |
|---|---|
| records a second, elapsed | 21610 |
| records a second, in the engine | 22045 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.25 |
| files at the end | 280, 1132 MiB |
| memory at most | 306 MiB |
| calls of merge operators | 8360678 |
| read | 19826997 found, 1613036 missing, digest 8cf16ab7b9052145 |
| contents | 8186514 pairs, digest 07a36107ce42a532 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 482.3 s |
| of that, counted by Linux as waiting for a disk | 39.2 s |
| CPU time, all threads | 597.8 s |
| `nvme2n1`: read, written | 16508, 43878 MiB |
| speed, both ways | 131 MB/s |
| requests | 2420 a second, 53 KiB each |
| busy | 21% of the time |
| queue depth while busy | 2.2 |
