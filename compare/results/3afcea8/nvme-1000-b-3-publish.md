xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-1000-b-3-publish.csv files=0 rate=1000 records=60000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 59939 | 80.6 | 34.8 | 1015.8 | 1933.3 | 2976.6 |
| begin | 59939 | 3.5 | 4.2 | 4.7 | 9.7 | 2773.6 |
| `get` that finds a value | 86069 | 13.4 | 6.4 | 286.7 | 401.4 | 522.8 |
| `get` that finds none | 12333 | 6.1 | 4.6 | 43.0 | 67.6 | 411.8 |
| scan of a prefix | 19232 | 93.2 | 43.0 | 720.9 | 1081.3 | 1351.6 |
| buffer the writes of a record | 60000 | 2.5 | 1.8 | 7.2 | 12.3 | 217.1 |
| commit | 59939 | 24.2 | 18.4 | 73.7 | 167.9 | 1811.0 |
| in it, `apply` of a record | 59999 | 22.8 | 17.4 | 71.7 | 163.8 | 1808.6 |
| in it, `apply` that ends a cycle | 1 | 324.9 | 324.9 | 324.9 | 324.9 | 324.9 |
| record, from arrival to commit | 60000 | 152.0 | 102.4 | 1146.9 | 2064.4 | 3055.5 |

Slowest transactions, in milliseconds, and the second they ended at: 3.0 at 0.2, 2.8 at 0.7, 2.8 at 27.9, 2.7 at 0.7, 2.6 at 0.4, 2.6 at 1.6, 2.5 at 0.6, 2.4 at 0.2, 2.4 at 0.1, 2.4 at 4.2.

| | fill | steady |
|---|---|---|
| seconds | 123.1 | 60.0 |
| received, keys and values | 3973 MiB | 52 MiB |
| written, as the program asked | 13414 MiB | 229 MiB |
| written, as Linux sent to the disk | 13440 MiB | 229 MiB |
| read from the disk | 418 MiB | 130 MiB |
| CPU seconds, all threads | 161.2 | 6.4 |
| slowest transaction, milliseconds | 22.1 | 3.0 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 12412 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.39 |
| files at the end | 247, 989 MiB |
| memory at most | 270 MiB |
| calls of merge operators | 2643766 |
| read | 148559 found, 12333 missing, digest 7c573cd843f86ee2 |
| contents | 8148252 pairs, digest 7a9eed9653ac000f |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 188.3 s |
| of that, counted by Linux as waiting for a disk | 3.4 s |
| CPU time, all threads | 172.1 s |
| `nvme2n1`: read, written | 957, 13917 MiB |
| speed, both ways | 83 MB/s |
| requests | 857 a second, 94 KiB each |
| busy | 4% of the time |
| queue depth while busy | 5.1 |
