xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-1000-a-1-before.csv rate=1000 records=60000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 59997 | 50.2 | 16.4 | 589.8 | 1081.3 | 2433.9 |
| begin | 59997 | 1.0 | 0.8 | 2.4 | 5.5 | 2395.1 |
| `get` that finds a value | 86069 | 8.4 | 2.4 | 143.4 | 319.5 | 671.5 |
| `get` that finds none | 12333 | 3.7 | 2.9 | 27.6 | 94.2 | 321.9 |
| scan of a prefix | 19232 | 61.4 | 38.9 | 450.6 | 786.4 | 1078.2 |
| buffer the writes of a record | 60000 | 1.4 | 0.7 | 6.3 | 9.7 | 116.1 |
| commit | 59997 | 15.4 | 10.5 | 59.4 | 167.9 | 2314.4 |
| in it, `apply` of a record | 59999 | 14.6 | 9.7 | 58.4 | 167.9 | 1770.4 |
| in it, `apply` that ends a cycle | 1 | 348.3 | 348.3 | 348.3 | 348.3 | 348.3 |
| in it, `publish` | 1 | 1963.8 | 1963.8 | 1963.8 | 1963.8 | 1963.8 |
| record, from arrival to commit | 60000 | 108.0 | 73.7 | 655.4 | 1146.9 | 2493.1 |

Slowest transactions, in milliseconds, and the second they ended at: 2.4 at 27.9, 2.3 at 30.0, 1.8 at 1.9, 1.8 at 30.0, 1.6 at 30.0, 1.6 at 30.0, 1.6 at 3.1, 1.6 at 3.1, 1.5 at 5.6, 1.5 at 0.0.

| | fill | steady |
|---|---|---|
| seconds | 125.6 | 60.0 |
| received, keys and values | 3973 MiB | 52 MiB |
| written, as the program asked | 13776 MiB | 259 MiB |
| written, as Linux sent to the disk | 13802 MiB | 259 MiB |
| read from the disk | 324 MiB | 92 MiB |
| CPU seconds, all threads | 157.0 | 4.7 |
| slowest transaction, milliseconds | 1214.5 | 2.4 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 19903 |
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
| time | 190.4 s |
| of that, counted by Linux as waiting for a disk | 3.4 s |
| CPU time, all threads | 166.0 s |
| `nvme2n1`: read, written | 812, 14316 MiB |
| speed, both ways | 83 MB/s |
| requests | 847 a second, 96 KiB each |
| busy | 4% of the time |
| queue depth while busy | 5.4 |
