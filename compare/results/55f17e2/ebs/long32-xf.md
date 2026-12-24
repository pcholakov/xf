xf /mnt/ebs/xf-compare/v3/store helper=1 retained=200000 timeline=results/ebs/long32-xf.csv batch=32 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 2795.0 | 2424.8 | 11272.2 | 15466.5 | 34979.3 |
| begin | 187500 | 2.1 | 1.3 | 2.2 | 327.7 | 2766.3 |
| `get` that finds a value | 8627690 | 10.9 | 1.4 | 45.1 | 983.0 | 3578.9 |
| `get` that finds none | 1212318 | 5.9 | 2.2 | 24.6 | 901.1 | 2778.5 |
| scan of a prefix | 1920032 | 153.1 | 20.5 | 1802.2 | 2687.0 | 6120.6 |
| buffer the writes of a record | 6000000 | 1.6 | 0.8 | 8.2 | 19.5 | 245.6 |
| commit | 187500 | 631.8 | 319.5 | 8912.9 | 13369.3 | 23064.5 |
| in it, `apply` of a record | 5999823 | 19.2 | 6.4 | 49.2 | 2359.3 | 16395.2 |
| in it, `apply` that ends a cycle | 177 | 459.5 | 217.1 | 1474.6 | 1727.6 | 1727.6 |

Slowest transactions, in milliseconds, and the second they ended at: 35.0 at 0.1, 28.4 at 0.2, 28.1 at 0.6, 28.1 at 0.2, 25.2 at 0.6, 25.0 at 0.1, 24.8 at 304.0, 24.6 at 181.5, 23.1 at 72.6, 22.6 at 172.4.

| | fill | steady |
|---|---|---|
| seconds | 158.4 | 528.4 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13414 MiB | 22193 MiB |
| written, as Linux sent to the disk | 13440 MiB | 22236 MiB |
| read from the disk | 417 MiB | 11433 MiB |
| CPU seconds, all threads | 139.7 | 351.7 |
| slowest transaction, milliseconds | 32.2 | 35.0 |

| steady | |
|---|---|
| records a second, elapsed | 11355 |
| records a second, in the engine | 11449 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.26 |
| files at the end | 279, 1106 MiB |
| memory at most | 302 MiB |
| calls of merge operators | 6920696 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 694.3 s |
| of that, counted by Linux as waiting for a disk | 204.3 s |
| CPU time, all threads | 496.2 s |
| `nvme1n1`: read, written | 12314, 36405 MiB |
| speed, both ways | 74 MB/s |
| requests | 1092 a second, 66 KiB each |
| busy | 58% of the time |
| queue depth while busy | 2.3 |
