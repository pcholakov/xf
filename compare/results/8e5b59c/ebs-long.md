xf /mnt/ebs/xf-pauses/store retained=200000 timeline=results/ebs-long-final.csv batch=32 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 8400.0 | 7209.0 | 25690.1 | 37748.7 | 54851.2 |
| begin | 187500 | 1.6 | 1.5 | 2.3 | 18.9 | 69.1 |
| `get` that finds a value | 8627690 | 25.4 | 1.6 | 884.7 | 1671.2 | 10279.1 |
| `get` that finds none | 1212318 | 130.9 | 19.5 | 1540.1 | 2064.4 | 8068.6 |
| scan of a prefix | 1920032 | 379.9 | 38.9 | 2818.0 | 3801.1 | 13158.0 |
| buffer the writes of a record | 6000000 | 1.7 | 0.8 | 8.4 | 20.0 | 481.6 |
| commit | 187500 | 2435.7 | 385.0 | 17301.5 | 26214.4 | 45248.0 |
| in it, `apply` of a record | 5999823 | 75.0 | 11.8 | 1179.6 | 8126.5 | 15995.2 |
| in it, `apply` that ends a cycle | 177 | 5797.1 | 5767.2 | 6946.8 | 8863.2 | 8863.2 |
| in it, `publish` | 177 | 17813.5 | 18350.1 | 19922.9 | 23387.4 | 23387.4 |

Slowest transactions, in milliseconds, and the second they ended at: 54.9 at 1495.0, 53.9 at 411.9, 52.9 at 1206.7, 52.6 at 102.9, 52.3 at 932.9, 52.2 at 269.3, 51.3 at 1334.9, 51.0 at 1318.9, 50.7 at 1385.7, 50.3 at 1291.6.

| | fill | steady |
|---|---|---|
| seconds | 208.1 | 1579.3 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 23354 MiB | 37685 MiB |
| written, as Linux sent to the disk | 23399 MiB | 37758 MiB |
| read from the disk | 2242 MiB | 45063 MiB |
| CPU seconds, all threads | 100.1 | 372.0 |
| slowest transaction, milliseconds | 88.4 | 54.9 |

| steady | |
|---|---|
| records a second, elapsed | 3799 |
| records a second, in the engine | 3810 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.23 |
| files at the end | 1957 MiB |
| memory at most | 262 MiB |
| calls of merge operators | 6920564 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 1801.3 s |
| of that, counted by Linux as waiting for a disk | 849.7 s |
| CPU time, all threads | 477.0 s |
| `nvme1n1`: read, written | 48537, 62167 MiB |
| speed, both ways | 64 MB/s |
| requests | 1184 a second, 53 KiB each |
| busy | 70% of the time |
| queue depth while busy | 1.8 |
