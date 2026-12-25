xf /mnt/ebs/xf-v4/store retained=2000000 timeline=results/ebs/large-hard-xf.csv helper=1 batch=2 random=100 records=4000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 2000000 | 1153.9 | 36.9 | 10223.6 | 15990.8 | 42032.8 |
| begin | 2000000 | 0.8 | 0.6 | 1.5 | 13.1 | 3221.0 |
| `get` that finds a value | 5760005 | 115.3 | 2.0 | 1114.1 | 2097.2 | 8418.4 |
| `get` that finds none | 799989 | 22.4 | 4.5 | 835.6 | 1212.4 | 4582.5 |
| scan of a prefix | 1279968 | 1213.5 | 901.1 | 4456.4 | 6815.7 | 35941.4 |
| buffer the writes of a record | 4000000 | 1.6 | 0.8 | 8.1 | 20.0 | 571.4 |
| commit | 2000000 | 32.3 | 25.6 | 110.6 | 606.2 | 5271.2 |
| in it, `apply` of a record | 3999882 | 15.3 | 9.5 | 63.5 | 204.8 | 5120.5 |
| in it, `apply` that ends a cycle | 118 | 2678.9 | 2752.5 | 3866.6 | 4032.6 | 4032.6 |

Slowest transactions, in milliseconds, and the second they ended at: 42.0 at 2184.6, 30.1 at 578.9, 25.6 at 773.9, 24.3 at 1196.8, 24.2 at 2176.7, 23.4 at 2118.2, 23.0 at 648.9, 23.0 at 49.5, 22.8 at 505.8, 22.8 at 1356.8.

| | fill | steady |
|---|---|---|
| seconds | 3870.9 | 2313.7 |
| received, keys and values | 39727 MiB | 3479 MiB |
| written, as the program asked | 334048 MiB | 32038 MiB |
| written, as Linux sent to the disk | 334682 MiB | 32099 MiB |
| read from the disk | 176718 MiB | 78530 MiB |
| CPU seconds, all threads | 1991.7 | 484.6 |
| slowest transaction, milliseconds | 170.5 | 42.0 |

| steady | |
|---|---|
| records a second, elapsed | 1729 |
| records a second, in the engine | 1733 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 9.23 |
| files at the end | 2128, 14748 MiB |
| memory at most | 692 MiB |
| calls of merge operators | 28880494 |
| read | 9919887 found, 799989 missing, digest 768e09e368a3feac |
| contents | 78401727 pairs, digest 573aec98f5e74f45 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 6337.1 s |
| of that, counted by Linux as waiting for a disk | 2427.7 s |
| CPU time, all threads | 2529.7 s |
| `nvme1n1`: read, written | 269777, 373270 MiB |
| speed, both ways | 106 MB/s |
| requests | 1309 a second, 79 KiB each |
| busy | 77% of the time |
| queue depth while busy | 2.1 |
