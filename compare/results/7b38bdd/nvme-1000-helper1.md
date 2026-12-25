xf /mnt/nvme/xf-pauses/store retained=200000 helper=1 timeline=results/nvme-1000-helper1.csv batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 99912 | 68.5 | 13.3 | 1081.3 | 1867.8 | 5038.3 |
| begin | 99912 | 0.9 | 0.6 | 1.2 | 4.9 | 3883.6 |
| `get` that finds a value | 143465 | 8.1 | 1.8 | 147.5 | 376.8 | 1469.5 |
| `get` that finds none | 20536 | 20.1 | 19.5 | 122.9 | 335.9 | 495.2 |
| scan of a prefix | 32020 | 118.2 | 38.9 | 753.7 | 1048.6 | 2062.6 |
| buffer the writes of a record | 100000 | 1.2 | 0.6 | 5.9 | 8.7 | 149.1 |
| commit | 99912 | 12.8 | 7.9 | 50.2 | 278.5 | 2743.5 |
| in it, `apply` of a record | 99997 | 12.2 | 7.4 | 49.2 | 286.7 | 2547.8 |
| in it, `apply` that ends a cycle | 3 | 205.9 | 188.4 | 248.7 | 248.7 | 248.7 |
| in it, `publish` | 3 | 2258.7 | 2359.3 | 2492.8 | 2492.8 | 2492.8 |
| record, from arrival to commit | 100000 | 129.1 | 69.6 | 1179.6 | 2031.6 | 5096.1 |

Slowest transactions, in milliseconds, and the second they ended at: 5.0 at 27.9, 3.9 at 27.9, 3.7 at 95.6, 3.4 at 0.3, 3.4 at 61.8, 3.2 at 61.7, 3.0 at 61.7, 2.9 at 0.4, 2.9 at 0.4, 2.9 at 0.2.

| | fill | steady |
|---|---|---|
| seconds | 78.3 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 23284 MiB | 854 MiB |
| written, as Linux sent to the disk | 23328 MiB | 855 MiB |
| read from the disk | 2257 MiB | 663 MiB |
| CPU seconds, all threads | 100.0 | 6.4 |
| slowest transaction, milliseconds | 596.0 | 5.0 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 14603 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 9.83 |
| files at the end | 251, 1708 MiB |
| memory at most | 251 MiB |
| calls of merge operators | 2672873 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 183.5 s |
| of that, counted by Linux as waiting for a disk | 6.4 s |
| CPU time, all threads | 110.5 s |
| `nvme2n1`: read, written | 4035, 24558 MiB |
| speed, both ways | 163 MB/s |
| requests | 1745 a second, 91 KiB each |
| busy | 9% of the time |
| queue depth while busy | 4.7 |
