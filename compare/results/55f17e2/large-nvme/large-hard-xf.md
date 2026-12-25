xf /mnt/nvme/xf-v4/store retained=2000000 timeline=results/nvme/large-hard-xf.csv helper=1 batch=2 random=100 records=10000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 5000000 | 319.6 | 33.8 | 3080.2 | 4718.6 | 12248.7 |
| begin | 5000000 | 0.8 | 0.6 | 1.6 | 14.3 | 3090.2 |
| `get` that finds a value | 14399988 | 29.3 | 1.8 | 401.4 | 589.8 | 3411.7 |
| `get` that finds none | 1999996 | 8.2 | 3.6 | 155.6 | 417.8 | 3074.5 |
| scan of a prefix | 3199964 | 313.0 | 208.9 | 1409.0 | 1835.0 | 7089.0 |
| buffer the writes of a record | 10000000 | 1.5 | 0.7 | 7.2 | 16.9 | 690.1 |
| commit | 5000000 | 28.0 | 23.0 | 98.3 | 352.3 | 5418.5 |
| in it, `apply` of a record | 9999705 | 13.2 | 8.2 | 56.3 | 135.2 | 4804.4 |
| in it, `apply` that ends a cycle | 295 | 1784.2 | 1769.5 | 2424.8 | 2789.7 | 2789.7 |

Slowest transactions, in milliseconds, and the second they ended at: 12.2 at 1392.4, 10.9 at 1287.1, 10.9 at 993.4, 10.7 at 1118.3, 10.7 at 717.9, 10.2 at 770.8, 10.1 at 622.4, 10.0 at 1225.0, 9.9 at 1373.6, 9.9 at 1455.0.

| | fill | steady |
|---|---|---|
| seconds | 1643.9 | 1610.4 |
| received, keys and values | 39727 MiB | 8698 MiB |
| written, as the program asked | 334050 MiB | 80070 MiB |
| written, as Linux sent to the disk | 334684 MiB | 80223 MiB |
| read from the disk | 176775 MiB | 199262 MiB |
| CPU seconds, all threads | 1842.8 | 940.8 |
| slowest transaction, milliseconds | 78.9 | 12.2 |

| steady | |
|---|---|
| records a second, elapsed | 6210 |
| records a second, in the engine | 6257 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 9.22 |
| files at the end | 2234, 15553 MiB |
| memory at most | 735 MiB |
| calls of merge operators | 33200876 |
| read | 24799878 found, 1999996 missing, digest 6d303b457699037b |
| contents | 78401809 pairs, digest 0d9e44df3b26ed98 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 3322.7 s |
| of that, counted by Linux as waiting for a disk | 548.9 s |
| CPU time, all threads | 2833.5 s |
| `nvme2n1`: read, written | 391267, 422372 MiB |
| speed, both ways | 257 MB/s |
| requests | 4502 a second, 56 KiB each |
| busy | 48% of the time |
| queue depth while busy | 1.8 |
