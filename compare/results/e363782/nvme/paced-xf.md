xf /mnt/nvme/xf-compare/store retained=200000 timeline=results-after/nvme/paced-xf.csv records=400000 batch=32 rate=4000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 338177 | 102.8 | 14.6 | 1146.9 | 4980.7 | 71172.2 |
| begin | 338177 | 0.8 | 0.8 | 2.1 | 6.1 | 146.5 |
| `get` that finds a value | 573967 | 10.7 | 2.0 | 139.3 | 368.6 | 825.3 |
| `get` that finds none | 82025 | 23.4 | 16.9 | 303.1 | 417.8 | 731.0 |
| scan of a prefix | 127988 | 105.5 | 33.8 | 720.9 | 1048.6 | 1567.3 |
| buffer the writes of a record | 400000 | 1.4 | 0.7 | 6.3 | 12.5 | 377.0 |
| commit | 338177 | 36.5 | 8.4 | 286.7 | 3670.0 | 71168.9 |
| in it, `apply` of a record | 399989 | 28.4 | 7.9 | 192.5 | 753.7 | 26926.3 |
| in it, `apply` that ends a cycle | 11 | 57204.8 | 57671.7 | 59649.8 | 59649.8 | 59649.8 |
| in it, `publish` | 11 | 10577.7 | 10747.9 | 13545.7 | 13545.7 | 13545.7 |
| record, from arrival to commit | 400000 | 1187.0 | 79.9 | 28835.8 | 65011.7 | 74375.3 |

Slowest transactions, in milliseconds, and the second they ended at: 71.2 at 83.3, 69.2 at 15.5, 69.0 at 91.7, 68.9 at 24.0, 68.8 at 57.8, 68.7 at 49.4, 67.5 at 66.3, 66.8 at 74.8, 66.3 at 40.9, 65.9 at 32.4.

| | fill | steady |
|---|---|---|
| seconds | 124.1 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23587 MiB | 2276 MiB |
| written, as Linux sent to the disk | 23594 MiB | 2276 MiB |
| read from the disk | 2823 MiB | 2116 MiB |
| CPU seconds, all threads | 115.7 | 25.7 |
| slowest transaction, milliseconds | 70.3 | 71.2 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 11511 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.54 |
| files at the end | 1765 MiB |
| memory at most | 290 MiB |
| calls of merge operators | 4884877 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 228.9 s |
| of that, counted by Linux as waiting for a disk | 14.4 s |
| CPU time, all threads | 145.3 s |
| `nvme2n1`: read, written | 6050, 26029 MiB |
| speed, both ways | 147 MB/s |
| requests | 1585 a second, 91 KiB each |
| busy | 9% of the time |
| queue depth while busy | 7.9 |
