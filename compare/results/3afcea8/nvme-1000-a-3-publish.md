xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-1000-a-3-publish.csv files=0 rate=1000 records=60000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 59938 | 84.4 | 36.9 | 983.0 | 1900.5 | 2818.4 |
| begin | 59938 | 3.7 | 4.4 | 5.4 | 10.5 | 2534.4 |
| `get` that finds a value | 86069 | 14.2 | 6.5 | 286.7 | 401.4 | 654.1 |
| `get` that finds none | 12333 | 6.4 | 5.0 | 47.1 | 84.0 | 444.8 |
| scan of a prefix | 19232 | 97.1 | 45.1 | 720.9 | 983.0 | 1428.2 |
| buffer the writes of a record | 60000 | 2.5 | 1.9 | 7.3 | 13.3 | 116.5 |
| commit | 59938 | 25.4 | 19.5 | 75.8 | 184.3 | 1287.3 |
| in it, `apply` of a record | 59999 | 23.9 | 17.9 | 73.7 | 176.1 | 1285.8 |
| in it, `apply` that ends a cycle | 1 | 379.6 | 379.6 | 379.6 | 379.6 | 379.6 |
| record, from arrival to commit | 60000 | 155.9 | 104.4 | 1114.1 | 2064.4 | 3625.4 |

Slowest transactions, in milliseconds, and the second they ended at: 2.8 at 0.4, 2.6 at 27.9, 2.5 at 0.7, 2.5 at 0.3, 2.5 at 12.4, 2.5 at 0.2, 2.4 at 0.2, 2.4 at 0.6, 2.4 at 0.5, 2.4 at 0.2.

| | fill | steady |
|---|---|---|
| seconds | 123.4 | 60.0 |
| received, keys and values | 3973 MiB | 52 MiB |
| written, as the program asked | 13414 MiB | 229 MiB |
| written, as Linux sent to the disk | 13440 MiB | 229 MiB |
| read from the disk | 416 MiB | 129 MiB |
| CPU seconds, all threads | 162.8 | 6.6 |
| slowest transaction, milliseconds | 23.5 | 2.8 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 11866 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.39 |
| files at the end | 247, 989 MiB |
| memory at most | 268 MiB |
| calls of merge operators | 2643766 |
| read | 148559 found, 12333 missing, digest 7c573cd843f86ee2 |
| contents | 8148252 pairs, digest 7a9eed9653ac000f |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 188.5 s |
| of that, counted by Linux as waiting for a disk | 3.4 s |
| CPU time, all threads | 173.9 s |
| `nvme2n1`: read, written | 952, 13917 MiB |
| speed, both ways | 83 MB/s |
| requests | 856 a second, 94 KiB each |
| busy | 4% of the time |
| queue depth while busy | 5.3 |
