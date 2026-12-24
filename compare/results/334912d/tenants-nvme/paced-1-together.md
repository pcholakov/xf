together /mnt/nvme/xf-together/store retained=200000 timeline=results/paced-1-together.csv tenants=1 table_kib=2048 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 99933 | 87.3 | 21.5 | 1114.1 | 1802.2 | 7570.8 |
| begin | 99933 | 0.0 | 0.0 | 0.1 | 0.2 | 1.2 |
| `get` that finds a value | 143465 | 8.9 | 2.4 | 151.6 | 401.4 | 625.3 |
| `get` that finds none | 20536 | 3.8 | 3.2 | 22.0 | 108.5 | 423.3 |
| scan of a prefix | 32020 | 82.1 | 36.9 | 704.5 | 917.5 | 1243.2 |
| buffer the writes of a record | 100000 | 2.2 | 1.5 | 7.8 | 17.4 | 369.8 |
| commit | 99933 | 45.2 | 14.8 | 360.4 | 1638.4 | 7566.5 |
| in it, `apply` of a record | 99997 | 43.8 | 13.6 | 360.4 | 1638.4 | 2836.7 |
| in it, `apply` that defines a root | 3 | 2478.6 | 2228.2 | 3134.7 | 3134.7 | 3134.7 |
| in it, `publish` | 3 | 4343.8 | 4456.4 | 4965.9 | 4965.9 | 4965.9 |
| record, from arrival to commit | 100000 | 149.6 | 77.8 | 1212.4 | 1933.3 | 8476.8 |

Slowest transactions, in milliseconds, and the second they ended at: 7.6 at 30.0, 7.1 at 63.8, 5.8 at 97.7, 3.8 at 0.2, 3.1 at 0.3, 2.9 at 32.2, 2.8 at 64.0, 2.5 at 3.8, 2.5 at 1.1, 2.4 at 35.1.

| | fill | steady |
|---|---|---|
| seconds | 161.2 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 13176 MiB | 326 MiB |
| written, as Linux sent to the disk | 13275 MiB | 329 MiB |
| read from the disk | 409 MiB | 159 MiB |
| CPU seconds, all threads | 138.5 | 7.1 |
| slowest transaction, milliseconds | 45.1 | 7.6 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 11458 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 3.78 |
| files at the end | 907, 917 MiB |
| memory at most | 355 MiB |
| calls of merge operators | 2672546 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 265.9 s |
| of that, counted by Linux as waiting for a disk | 10.1 s |
| CPU time, all threads | 149.8 s |
| `nvme2n1`: read, written | 1022, 14579 MiB |
| speed, both ways | 62 MB/s |
| requests | 910 a second, 66 KiB each |
| busy | 6% of the time |
| queue depth while busy | 1.7 |
