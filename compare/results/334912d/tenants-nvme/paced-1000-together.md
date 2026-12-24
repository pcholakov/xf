together /mnt/nvme/xf-together/store retained=200000 timeline=results/paced-1000-together.csv tenants=1000 table_kib=2048 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 81781 | 351.1 | 19.5 | 3473.4 | 37748.7 | 43765.2 |
| begin | 81781 | 1.5 | 1.5 | 3.1 | 4.4 | 29.0 |
| `get` that finds a value | 143465 | 14.5 | 2.4 | 270.3 | 393.2 | 583.4 |
| `get` that finds none | 20536 | 3.5 | 2.3 | 16.4 | 159.7 | 378.8 |
| scan of a prefix | 32020 | 83.5 | 12.8 | 557.1 | 770.0 | 1162.7 |
| buffer the writes of a record | 100000 | 2.8 | 2.2 | 9.5 | 15.6 | 320.5 |
| commit | 81781 | 287.1 | 10.8 | 3342.3 | 36700.2 | 41830.3 |
| in it, `apply` of a record | 99997 | 229.7 | 8.4 | 2162.7 | 2555.9 | 8625.2 |
| in it, `apply` that defines a root | 3 | 8760.6 | 8650.8 | 9115.7 | 9115.7 | 9115.7 |
| in it, `publish` | 3 | 15197.2 | 15466.5 | 15981.0 | 15981.0 | 15981.0 |
| record, from arrival to commit | 100000 | 35858.7 | 79.9 | 503316.5 | 570425.3 | 573585.3 |

Slowest transactions, in milliseconds, and the second they ended at: 43.8 at 64.9, 43.0 at 98.4, 42.8 at 98.8, 42.6 at 65.5, 42.4 at 99.4, 42.3 at 65.7, 42.3 at 64.1, 42.0 at 64.8, 41.9 at 64.7, 41.5 at 65.8.

| | fill | steady |
|---|---|---|
| seconds | 582.3 | 100.3 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 46302 MiB | 2167 MiB |
| written, as Linux sent to the disk | 46953 MiB | 2189 MiB |
| read from the disk | 31965 MiB | 2279 MiB |
| CPU seconds, all threads | 403.7 | 20.2 |
| slowest transaction, milliseconds | 135.7 | 43.8 |

| steady | |
|---|---|
| records a second, elapsed | 997 |
| records a second, in the engine | 3483 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 25.16 |
| files at the end | 2235, 1101 MiB |
| memory at most | 778 MiB |
| calls of merge operators | 2673348 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 692.1 s |
| of that, counted by Linux as waiting for a disk | 56.2 s |
| CPU time, all threads | 431.3 s |
| `nvme2n1`: read, written | 35334, 60973 MiB |
| speed, both ways | 146 MB/s |
| requests | 2594 a second, 55 KiB each |
| busy | 19% of the time |
| queue depth while busy | 1.4 |
