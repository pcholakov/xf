xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-1000-b-1-before.csv rate=1000 records=60000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 59994 | 61.0 | 16.1 | 933.9 | 1409.0 | 3513.8 |
| begin | 59994 | 1.0 | 0.8 | 2.0 | 5.5 | 2251.8 |
| `get` that finds a value | 86069 | 11.3 | 2.4 | 319.5 | 466.9 | 746.9 |
| `get` that finds none | 12333 | 3.7 | 2.9 | 27.6 | 50.2 | 463.4 |
| scan of a prefix | 19232 | 82.1 | 39.9 | 704.5 | 917.5 | 1235.0 |
| buffer the writes of a record | 60000 | 1.4 | 0.7 | 6.8 | 9.0 | 134.3 |
| commit | 59994 | 15.3 | 10.0 | 58.4 | 172.0 | 3509.8 |
| in it, `apply` of a record | 59999 | 14.5 | 9.2 | 57.3 | 172.0 | 2023.1 |
| in it, `apply` that ends a cycle | 1 | 281.9 | 281.9 | 281.9 | 281.9 | 281.9 |
| in it, `publish` | 1 | 3225.4 | 3225.4 | 3225.4 | 3225.4 | 3225.4 |
| record, from arrival to commit | 60000 | 119.8 | 73.7 | 999.4 | 1474.6 | 3571.1 |

Slowest transactions, in milliseconds, and the second they ended at: 3.5 at 30.0, 2.6 at 30.0, 2.3 at 27.9, 2.0 at 30.0, 1.9 at 5.6, 1.9 at 22.8, 1.9 at 3.4, 1.8 at 1.0, 1.8 at 3.5, 1.7 at 0.8.

| | fill | steady |
|---|---|---|
| seconds | 126.1 | 60.0 |
| received, keys and values | 3973 MiB | 52 MiB |
| written, as the program asked | 13776 MiB | 259 MiB |
| written, as Linux sent to the disk | 13802 MiB | 259 MiB |
| read from the disk | 327 MiB | 92 MiB |
| CPU seconds, all threads | 157.0 | 4.9 |
| slowest transaction, milliseconds | 1216.1 | 3.5 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 16399 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.96 |
| files at the end | 247, 1001 MiB |
| memory at most | 269 MiB |
| calls of merge operators | 2643766 |
| read | 148559 found, 12333 missing, digest 7c573cd843f86ee2 |
| contents | 8148252 pairs, digest 7a9eed9653ac000f |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 190.8 s |
| of that, counted by Linux as waiting for a disk | 3.9 s |
| CPU time, all threads | 166.2 s |
| `nvme2n1`: read, written | 814, 14316 MiB |
| speed, both ways | 83 MB/s |
| requests | 844 a second, 96 KiB each |
| busy | 5% of the time |
| queue depth while busy | 4.6 |
