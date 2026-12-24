xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-1000-a-1-before.csv rate=1000 records=60000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 58555 | 136.5 | 33.8 | 2228.2 | 3604.5 | 18851.6 |
| begin | 58555 | 3.1 | 4.0 | 4.9 | 10.5 | 1248.3 |
| `get` that finds a value | 86069 | 30.3 | 5.4 | 933.9 | 1179.6 | 5482.7 |
| `get` that finds none | 12333 | 6.9 | 4.9 | 47.1 | 84.0 | 1038.5 |
| scan of a prefix | 19232 | 183.6 | 43.0 | 1900.5 | 2818.0 | 8069.7 |
| buffer the writes of a record | 60000 | 2.3 | 1.6 | 7.3 | 14.1 | 221.6 |
| commit | 58555 | 24.7 | 18.4 | 77.8 | 172.0 | 18836.8 |
| in it, `apply` of a record | 59999 | 22.5 | 16.9 | 73.7 | 188.4 | 1001.2 |
| in it, `apply` that ends a cycle | 1 | 455.4 | 455.4 | 455.4 | 455.4 | 455.4 |
| in it, `publish` | 1 | 18377.1 | 18377.1 | 18377.1 | 18377.1 | 18377.1 |
| record, from arrival to commit | 60000 | 264.0 | 102.4 | 2752.5 | 6029.3 | 26670.4 |

Slowest transactions, in milliseconds, and the second they ended at: 18.9 at 30.0, 8.8 at 33.0, 8.7 at 30.0, 8.3 at 22.8, 8.3 at 6.8, 7.6 at 37.5, 7.5 at 54.6, 7.1 at 5.8, 5.9 at 34.0, 5.7 at 36.1.

| | fill | steady |
|---|---|---|
| seconds | 176.2 | 60.0 |
| received, keys and values | 3973 MiB | 52 MiB |
| written, as the program asked | 13773 MiB | 261 MiB |
| written, as Linux sent to the disk | 13799 MiB | 262 MiB |
| read from the disk | 321 MiB | 92 MiB |
| CPU seconds, all threads | 157.1 | 6.5 |
| slowest transaction, milliseconds | 1967.8 | 18.9 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 7509 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 5.01 |
| files at the end | 247, 1001 MiB |
| memory at most | 269 MiB |
| calls of merge operators | 2643766 |
| read | 148559 found, 12333 missing, digest 7c573cd843f86ee2 |
| contents | 8148252 pairs, digest 7a9eed9653ac000f |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 243.4 s |
| of that, counted by Linux as waiting for a disk | 28.6 s |
| CPU time, all threads | 168.1 s |
| `nvme1n1`: read, written | 811, 14316 MiB |
| speed, both ways | 65 MB/s |
| requests | 432 a second, 147 KiB each |
| busy | 26% of the time |
| queue depth while busy | 3.6 |
