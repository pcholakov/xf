xf /mnt/nvme/xf-v4/store retained=2000000 timeline=results/nvme/large-xf.csv helper=1 batch=2 records=10000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 5000000 | 292.3 | 32.8 | 2883.6 | 4456.4 | 12275.8 |
| begin | 5000000 | 0.7 | 0.6 | 1.5 | 14.1 | 3165.7 |
| `get` that finds a value | 14399988 | 26.7 | 1.7 | 385.0 | 557.1 | 4435.8 |
| `get` that finds none | 1999996 | 7.6 | 3.6 | 143.4 | 409.6 | 2687.0 |
| scan of a prefix | 3199964 | 283.6 | 196.6 | 1343.5 | 1736.7 | 6582.8 |
| buffer the writes of a record | 10000000 | 1.4 | 0.7 | 7.2 | 16.4 | 638.4 |
| commit | 5000000 | 27.2 | 22.5 | 96.3 | 311.3 | 5472.8 |
| in it, `apply` of a record | 9999705 | 12.9 | 7.9 | 54.3 | 124.9 | 4435.3 |
| in it, `apply` that ends a cycle | 295 | 1713.2 | 1703.9 | 2424.8 | 2889.7 | 2889.7 |

Slowest transactions, in milliseconds, and the second they ended at: 12.3 at 717.1, 9.9 at 214.6, 9.8 at 722.2, 9.7 at 1202.5, 9.7 at 1403.9, 9.6 at 1078.1, 9.6 at 1235.9, 9.6 at 1380.2, 9.5 at 974.7, 9.3 at 1313.2.

| | fill | steady |
|---|---|---|
| seconds | 1748.2 | 1473.2 |
| received, keys and values | 39727 MiB | 8698 MiB |
| written, as the program asked | 197777 MiB | 48526 MiB |
| written, as Linux sent to the disk | 198144 MiB | 48617 MiB |
| read from the disk | 74888 MiB | 129566 MiB |
| CPU seconds, all threads | 2145.1 | 985.6 |
| slowest transaction, milliseconds | 83.4 | 12.3 |

| steady | |
|---|---|
| records a second, elapsed | 6788 |
| records a second, in the engine | 6842 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 5.59 |
| files at the end | 2234, 9025 MiB |
| memory at most | 733 MiB |
| calls of merge operators | 33200876 |
| read | 24799878 found, 1999996 missing, digest e73cd78797c6af2c |
| contents | 78401809 pairs, digest 2fe77f7745cb8bf8 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 3276.0 s |
| of that, counted by Linux as waiting for a disk | 439.7 s |
| CPU time, all threads | 3176.8 s |
| `nvme2n1`: read, written | 213250, 251531 MiB |
| speed, both ways | 149 MB/s |
| requests | 3309 a second, 44 KiB each |
| busy | 37% of the time |
| queue depth while busy | 1.6 |
