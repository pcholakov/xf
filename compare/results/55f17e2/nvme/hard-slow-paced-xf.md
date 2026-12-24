xf /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/hard-slow-paced-xf.csv helper=1 records=400000 batch=32 rate=1000 records=100000 random=100

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 99917 | 79.0 | 31.2 | 868.4 | 1867.8 | 4063.5 |
| begin | 99917 | 3.6 | 3.6 | 4.0 | 9.7 | 2536.9 |
| `get` that finds a value | 143465 | 15.6 | 6.0 | 258.0 | 385.0 | 733.6 |
| `get` that finds none | 20536 | 5.7 | 4.0 | 36.9 | 200.7 | 482.8 |
| scan of a prefix | 32020 | 87.3 | 25.1 | 606.2 | 868.4 | 1614.7 |
| buffer the writes of a record | 100000 | 2.2 | 1.6 | 6.1 | 10.0 | 434.0 |
| commit | 99917 | 21.6 | 16.9 | 61.4 | 249.9 | 1776.7 |
| in it, `apply` of a record | 99997 | 20.4 | 15.4 | 60.4 | 229.4 | 1774.5 |
| in it, `apply` that ends a cycle | 3 | 245.1 | 213.0 | 342.9 | 342.9 | 342.9 |
| record, from arrival to commit | 100000 | 148.4 | 98.3 | 983.0 | 1998.8 | 5325.9 |

Slowest transactions, in milliseconds, and the second they ended at: 4.1 at 0.5, 2.8 at 0.2, 2.6 at 95.6, 2.6 at 0.0, 2.6 at 0.6, 2.6 at 95.7, 2.5 at 0.2, 2.5 at 0.0, 2.5 at 0.1, 2.5 at 0.4.

| | fill | steady |
|---|---|---|
| seconds | 96.6 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 22559 MiB | 780 MiB |
| written, as Linux sent to the disk | 22603 MiB | 781 MiB |
| read from the disk | 2764 MiB | 573 MiB |
| CPU seconds, all threads | 119.6 | 9.2 |
| slowest transaction, milliseconds | 20.1 | 4.1 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 12665 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 8.98 |
| files at the end | 249, 1701 MiB |
| memory at most | 268 MiB |
| calls of merge operators | 2672749 |
| read | 247523 found, 20536 missing, digest 1ddc1e529588b6a2 |
| contents | 8148888 pairs, digest 1f973a000cf7928a |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 201.7 s |
| of that, counted by Linux as waiting for a disk | 6.5 s |
| CPU time, all threads | 132.9 s |
| `nvme2n1`: read, written | 4475, 23754 MiB |
| speed, both ways | 147 MB/s |
| requests | 1586 a second, 90 KiB each |
| busy | 7% of the time |
| queue depth while busy | 4.9 |
