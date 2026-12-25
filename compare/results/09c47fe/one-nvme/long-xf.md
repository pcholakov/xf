xf /mnt/nvme/xf-v4/store partitions=1 retained=200000 timeline=final/nvme/long-xf.csv helper=1 batch=2 records=8000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4000000 | 97.7 | 26.1 | 278.5 | 1015.8 | 2359.3 | 4128.8 | 6885.3 |
| begin | 4000000 | 0.7 | 0.4 | 0.6 | 2.4 | 18.4 | 385.0 | 1051.2 |
| `get` that finds a value | 11506971 | 5.7 | 1.2 | 17.4 | 43.0 | 393.2 | 540.7 | 1214.5 |
| `get` that finds none | 1613036 | 3.4 | 2.0 | 3.3 | 25.6 | 335.9 | 475.1 | 2290.7 |
| scan of a prefix | 2560008 | 64.7 | 18.4 | 172.0 | 622.6 | 966.7 | 1343.5 | 2618.2 |
| buffer the writes of a record | 8000000 | 1.3 | 0.7 | 2.9 | 6.8 | 16.9 | 25.1 | 468.1 |
| commit | 4000000 | 35.2 | 17.9 | 39.9 | 606.2 | 2228.2 | 4063.2 | 6881.5 |
| in it, `apply` of a record | 7999764 | 17.2 | 6.3 | 21.0 | 75.8 | 1376.3 | 3538.9 | 6873.2 |
| in it, `apply` that ends a cycle | 236 | 226.3 | 225.3 | 249.9 | 278.5 | 304.8 | 304.8 | 304.8 |
| transaction of 128, while filling | 35944 | 3347.2 | 1835.0 | 7340.0 | 12058.6 | 17825.8 | 20447.2 | 22529.9 |

Slowest transactions, in milliseconds, and the second they ended at: 6.9 at 47.4, 6.8 at 126.5, 6.7 at 99.3, 6.5 at 351.5, 6.5 at 178.7, 6.3 at 185.6, 6.3 at 323.4, 6.3 at 177.4, 6.2 at 87.4, 6.2 at 74.2.

| | fill | steady |
|---|---|---|
| seconds | 122.4 | 399.0 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 13414 MiB | 29506 MiB |
| written, as Linux sent to the disk | 13440 MiB | 29563 MiB |
| read from the disk | 408 MiB | 13896 MiB |
| CPU seconds, all threads | 151.4 | 492.1 |
| slowest transaction, milliseconds | 22.5 | 6.9 |

| steady | |
|---|---|
| records a second, elapsed | 20049 |
| records a second, in the engine | 20477 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.25 |
| files at the end | 280, 1132 MiB |
| memory at most | 307 MiB |
| calls of merge operators | 8360678 |
| read | 19826997 found, 1613036 missing, digest 8cf16ab7b9052145 |
| contents | 8186514 pairs, digest 07a36107ce42a532 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 525.4 s |
| of that, counted by Linux as waiting for a disk | 41.3 s |
| CPU time, all threads | 647.6 s |
| `nvme2n1`: read, written | 14780, 43873 MiB |
| speed, both ways | 117 MB/s |
| requests | 2007 a second, 57 KiB each |
| busy | 22% of the time |
| queue depth while busy | 1.9 |
