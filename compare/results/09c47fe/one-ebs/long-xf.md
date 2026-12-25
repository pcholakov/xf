xf /mnt/ebs/xf-v4/store partitions=1 retained=200000 timeline=final/ebs/long-xf.csv helper=1 batch=2 records=8000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4000000 | 175.4 | 28.2 | 311.3 | 2162.7 | 6291.5 | 10223.6 | 18247.6 |
| begin | 4000000 | 0.6 | 0.4 | 1.0 | 1.9 | 18.4 | 385.0 | 1276.1 |
| `get` that finds a value | 11506971 | 10.7 | 1.4 | 19.5 | 46.1 | 983.0 | 1474.6 | 5034.8 |
| `get` that finds none | 1613036 | 5.8 | 2.4 | 3.6 | 27.6 | 917.5 | 1179.6 | 4526.8 |
| scan of a prefix | 2560008 | 155.3 | 22.5 | 786.4 | 1802.2 | 2818.0 | 4849.7 | 13663.4 |
| buffer the writes of a record | 8000000 | 1.4 | 0.7 | 3.1 | 7.0 | 19.5 | 26.1 | 626.4 |
| commit | 4000000 | 39.4 | 19.5 | 45.1 | 172.0 | 5898.2 | 10223.6 | 18239.2 |
| in it, `apply` of a record | 7999764 | 19.2 | 6.9 | 24.1 | 59.4 | 1507.3 | 9437.2 | 18228.6 |
| in it, `apply` that ends a cycle | 236 | 246.8 | 245.8 | 270.3 | 335.9 | 713.8 | 713.8 | 713.8 |
| transaction of 128, while filling | 35944 | 4775.4 | 2228.2 | 12845.1 | 20447.2 | 26738.7 | 31457.3 | 33780.4 |

Slowest transactions, in milliseconds, and the second they ended at: 18.2 at 83.3, 18.1 at 407.1, 17.6 at 246.2, 17.1 at 672.0, 17.0 at 541.8, 16.8 at 692.7, 16.5 at 620.0, 16.5 at 88.8, 16.5 at 533.6, 16.4 at 679.1.

| | fill | steady |
|---|---|---|
| seconds | 173.8 | 710.8 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 13414 MiB | 29508 MiB |
| written, as Linux sent to the disk | 13440 MiB | 29565 MiB |
| read from the disk | 410 MiB | 13932 MiB |
| CPU seconds, all threads | 155.8 | 532.9 |
| slowest transaction, milliseconds | 33.8 | 18.2 |

| steady | |
|---|---|
| records a second, elapsed | 11256 |
| records a second, in the engine | 11404 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.25 |
| files at the end | 280, 1132 MiB |
| memory at most | 308 MiB |
| calls of merge operators | 8360678 |
| read | 19826997 found, 1613036 missing, digest 8cf16ab7b9052145 |
| contents | 8186514 pairs, digest 07a36107ce42a532 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 890.4 s |
| of that, counted by Linux as waiting for a disk | 255.9 s |
| CPU time, all threads | 693.0 s |
| `nvme1n1`: read, written | 14817, 43856 MiB |
| speed, both ways | 69 MB/s |
| requests | 993 a second, 68 KiB each |
| busy | 58% of the time |
| queue depth while busy | 2.2 |
