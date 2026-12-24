together /mnt/nvme/xf-together/store retained=200000 timeline=results/paced-200-together.csv tenants=200 table_kib=2048 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 99838 | 102.5 | 20.5 | 1343.5 | 1998.8 | 9812.8 |
| begin | 99838 | 0.4 | 0.4 | 0.7 | 1.0 | 27.0 |
| `get` that finds a value | 143465 | 9.1 | 2.6 | 172.0 | 393.2 | 579.0 |
| `get` that finds none | 20536 | 3.9 | 3.0 | 25.6 | 53.2 | 426.7 |
| scan of a prefix | 32020 | 73.4 | 23.0 | 557.1 | 786.4 | 915.9 |
| buffer the writes of a record | 100000 | 2.8 | 2.0 | 9.2 | 18.4 | 365.3 |
| commit | 99838 | 61.9 | 13.1 | 1212.4 | 1802.2 | 9807.1 |
| in it, `apply` of a record | 99997 | 59.3 | 10.8 | 1212.4 | 1802.2 | 2703.2 |
| in it, `apply` that defines a root | 3 | 2660.4 | 2687.0 | 2859.6 | 2859.6 | 2859.6 |
| in it, `publish` | 3 | 5862.3 | 5767.2 | 6941.6 | 6941.6 | 6941.6 |
| record, from arrival to commit | 100000 | 170.8 | 77.8 | 1441.8 | 2228.2 | 10963.7 |

Slowest transactions, in milliseconds, and the second they ended at: 9.8 at 30.0, 8.2 at 63.8, 7.6 at 97.7, 3.1 at 2.7, 3.0 at 2.5, 2.9 at 0.5, 2.9 at 0.4, 2.7 at 1.8, 2.7 at 32.2, 2.6 at 3.5.

| | fill | steady |
|---|---|---|
| seconds | 215.1 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 16453 MiB | 428 MiB |
| written, as Linux sent to the disk | 16623 MiB | 432 MiB |
| read from the disk | 622 MiB | 153 MiB |
| CPU seconds, all threads | 168.0 | 7.8 |
| slowest transaction, milliseconds | 38.3 | 9.8 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 9774 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.97 |
| files at the end | 1261, 940 MiB |
| memory at most | 399 MiB |
| calls of merge operators | 2672780 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 321.6 s |
| of that, counted by Linux as waiting for a disk | 16.2 s |
| CPU time, all threads | 181.7 s |
| `nvme2n1`: read, written | 1244, 19936 MiB |
| speed, both ways | 69 MB/s |
| requests | 1178 a second, 57 KiB each |
| busy | 8% of the time |
| queue depth while busy | 1.7 |
