xf /mnt/ebs/xf-v4/store partitions=1 retained=200000 timeline=final/ebs/paced-4000-xf.csv helper=1 batch=32 rate=4000 records=1200000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 996862 | 89.4 | 11.8 | 106.5 | 1769.5 | 3342.3 | 7733.2 | 31044.6 |
| begin | 996862 | 1.0 | 0.5 | 0.7 | 1.2 | 229.4 | 589.8 | 1333.6 |
| `get` that finds a value | 1722868 | 10.7 | 1.4 | 18.4 | 44.0 | 983.0 | 1409.0 | 5463.4 |
| `get` that finds none | 245142 | 4.3 | 2.2 | 3.3 | 24.1 | 819.2 | 1114.1 | 2710.3 |
| scan of a prefix | 384044 | 138.0 | 18.9 | 688.1 | 1736.7 | 2687.0 | 4456.4 | 7037.9 |
| buffer the writes of a record | 1200000 | 1.4 | 0.7 | 3.0 | 7.0 | 10.5 | 25.6 | 393.6 |
| commit | 996862 | 14.1 | 7.7 | 27.1 | 92.2 | 254.0 | 1081.3 | 4886.6 |
| in it, `apply` of a record | 1199965 | 11.2 | 6.8 | 22.0 | 48.1 | 163.8 | 475.1 | 2169.2 |
| in it, `apply` that ends a cycle | 35 | 248.0 | 237.6 | 294.9 | 406.4 | 406.4 | 406.4 | 406.4 |
| record, from arrival to commit | 1200000 | 806.3 | 73.7 | 1245.2 | 5374.0 | 134217.7 | 159383.6 | 164295.4 |
| transaction of 128, while filling | 35944 | 4736.0 | 2228.2 | 12582.9 | 20447.2 | 26738.7 | 30933.0 | 33733.0 |

Slowest transactions, in milliseconds, and the second they ended at: 31.0 at 0.1, 29.9 at 0.2, 28.1 at 0.2, 27.2 at 0.6, 23.5 at 0.6, 22.4 at 0.1, 19.1 at 0.8, 18.9 at 0.3, 18.6 at 0.3, 18.4 at 0.9.

| | fill | steady |
|---|---|---|
| seconds | 172.4 | 300.0 |
| received, keys and values | 3973 MiB | 1044 MiB |
| written, as the program asked | 13414 MiB | 4479 MiB |
| written, as Linux sent to the disk | 13440 MiB | 4487 MiB |
| read from the disk | 407 MiB | 1750 MiB |
| CPU seconds, all threads | 154.5 | 82.0 |
| slowest transaction, milliseconds | 33.7 | 31.0 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 13459 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.30 |
| files at the end | 279, 1113 MiB |
| memory at most | 277 MiB |
| calls of merge operators | 3464577 |
| read | 2971004 found, 245142 missing, digest 293e6eda092b55bc |
| contents | 8162587 pairs, digest 95e64c1f460619df |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 478.1 s |
| of that, counted by Linux as waiting for a disk | 63.8 s |
| CPU time, all threads | 240.3 s |
| `nvme1n1`: read, written | 2590, 18258 MiB |
| speed, both ways | 46 MB/s |
| requests | 429 a second, 104 KiB each |
| busy | 27% of the time |
| queue depth while busy | 2.7 |
