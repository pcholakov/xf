xf /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-full-noindex-xf.csv indexes=0 helper=1 batch=2 records=2000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 24000000 | 199.9 | 29.7 | 3866.6 | 7864.3 | 38831.0 |
| begin | 24000000 | 1.0 | 0.6 | 1.4 | 9.2 | 20967.1 |
| `get` that finds a value | 68941437 | 10.9 | 1.8 | 42.0 | 2293.8 | 27763.1 |
| `get` that finds none | 9778677 | 6.3 | 2.7 | 29.2 | 950.3 | 13234.0 |
| scan of a prefix | 15360184 | 141.0 | 22.5 | 3145.7 | 5767.2 | 38588.4 |
| buffer the writes of a record | 48000000 | 1.4 | 0.7 | 5.6 | 16.4 | 13018.1 |
| commit | 24000000 | 71.9 | 20.0 | 1802.2 | 7209.0 | 31950.5 |
| in it, `apply` of a record | 47998776 | 35.3 | 8.4 | 139.3 | 5636.1 | 31940.4 |
| in it, `apply` that ends a cycle | 1224 | 487.3 | 327.7 | 3014.7 | 6946.8 | 7505.1 |

Slowest transactions, in milliseconds, and the second they ended at: 26.5 at 75.3, 22.8 at 59.1, 21.8 at 39.5, 21.4 at 83.1, 20.7 at 0.2, 19.7 at 161.9, 18.8 at 23.6, 17.5 at 54.8, 17.4 at 75.2, 17.2 at 35.9.

| | fill | steady |
|---|---|---|
| seconds | 240.8 | 204.9 |
| received, keys and values | 84370 MiB | 36123 MiB |
| written, as the program asked | 278109 MiB | 151196 MiB |
| written, as Linux sent to the disk | 278634 MiB | 151485 MiB |
| read from the disk | 2325 MiB | 45259 MiB |
| CPU seconds, all threads | 3800.3 | 3233.5 |
| slowest transaction, milliseconds | 88.4 | 38.8 |

| steady | |
|---|---|
| records a second, elapsed | 234219 |
| records a second, in the engine | 240159 |
| bytes in a record | 789 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.19 |
| files at the end | 6440, 25572 MiB |
| memory at most | 6149 MiB |
| calls of merge operators | 0 |
| read | 118861825 found, 9778677 missing, digest 502721cb065cacc3 |
| contents | 165195842 pairs, digest b2d5fd3e39a04ed7 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 506.0 s |
| of that, counted by Linux as waiting for a disk | 22.5 s |
| CPU time, all threads | 7090.3 s |
| `nvme2n1`: read, written | 56038, 440070 MiB |
| speed, both ways | 1028 MB/s |
| requests | 12808 a second, 78 KiB each |
| busy | 43% of the time |
| queue depth while busy | 6.5 |
