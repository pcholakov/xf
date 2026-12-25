xf /mnt/ebs/xf-v4/store retained=2000000 timeline=results/ebs/large-xf.csv helper=1 batch=2 records=4000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 2000000 | 1076.2 | 37.9 | 9699.3 | 15204.4 | 53065.0 |
| begin | 2000000 | 0.8 | 0.6 | 1.7 | 13.6 | 3151.1 |
| `get` that finds a value | 5760005 | 107.1 | 2.0 | 1081.3 | 2031.6 | 41710.6 |
| `get` that finds none | 799989 | 20.6 | 4.5 | 802.8 | 1146.9 | 7419.5 |
| scan of a prefix | 1279968 | 1128.8 | 901.1 | 4194.3 | 6684.7 | 40277.7 |
| buffer the writes of a record | 4000000 | 1.7 | 0.8 | 8.4 | 20.0 | 404.5 |
| commit | 2000000 | 33.0 | 26.1 | 114.7 | 606.2 | 5273.6 |
| in it, `apply` of a record | 3999882 | 15.6 | 9.7 | 65.5 | 204.8 | 4766.4 |
| in it, `apply` that ends a cycle | 118 | 2649.8 | 2687.0 | 3984.3 | 3984.3 | 3984.3 |

Slowest transactions, in milliseconds, and the second they ended at: 53.1 at 358.1, 46.1 at 288.4, 24.6 at 479.1, 23.5 at 1550.9, 23.5 at 5.1, 23.4 at 1093.8, 23.3 at 502.4, 23.2 at 1881.6, 23.0 at 548.5, 23.0 at 1643.0.

| | fill | steady |
|---|---|---|
| seconds | 2887.8 | 2158.2 |
| received, keys and values | 39727 MiB | 3479 MiB |
| written, as the program asked | 197779 MiB | 19383 MiB |
| written, as Linux sent to the disk | 198146 MiB | 19420 MiB |
| read from the disk | 74789 MiB | 51310 MiB |
| CPU seconds, all threads | 2228.6 | 503.8 |
| slowest transaction, milliseconds | 140.6 | 53.1 |

| steady | |
|---|---|
| records a second, elapsed | 1853 |
| records a second, in the engine | 1858 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 5.58 |
| files at the end | 2128, 8567 MiB |
| memory at most | 689 MiB |
| calls of merge operators | 28880494 |
| read | 9919887 found, 799989 missing, digest d21dc83d62402f07 |
| contents | 78401727 pairs, digest 4a9bd151585dbfd8 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 5146.6 s |
| of that, counted by Linux as waiting for a disk | 1779.8 s |
| CPU time, all threads | 2782.0 s |
| `nvme1n1`: read, written | 134449, 221943 MiB |
| speed, both ways | 73 MB/s |
| requests | 1062 a second, 67 KiB each |
| busy | 66% of the time |
| queue depth while busy | 1.9 |
