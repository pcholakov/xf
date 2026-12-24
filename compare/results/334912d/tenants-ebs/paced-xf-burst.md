xf /mnt/ebs/xf-together/store retained=200000 timeline=results-ebs/paced-xf-burst.csv tenants=60 burst=80 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 96268 | 139.8 | 17.4 | 2490.4 | 8126.5 | 31590.9 |
| begin | 96268 | 0.7 | 0.7 | 1.2 | 2.1 | 27.9 |
| `get` that finds a value | 143710 | 13.9 | 1.8 | 688.1 | 999.4 | 3022.9 |
| `get` that finds none | 20298 | 2.9 | 2.3 | 17.9 | 30.7 | 911.0 |
| scan of a prefix | 31996 | 180.5 | 26.1 | 1867.8 | 2752.5 | 3929.4 |
| buffer the writes of a record | 100000 | 1.2 | 0.6 | 5.8 | 7.7 | 214.6 |
| commit | 96268 | 56.5 | 12.3 | 376.8 | 7995.4 | 31565.7 |
| in it, `apply` of a record | 99997 | 52.9 | 12.0 | 303.1 | 7864.3 | 10208.8 |
| in it, `apply` that ends a cycle | 3 | 10566.7 | 11272.2 | 13820.4 | 13820.4 | 13820.4 |
| in it, `publish` | 3 | 17904.9 | 17825.8 | 18208.0 | 18208.0 | 18208.0 |
| record, from arrival to commit | 100000 | 408.0 | 75.8 | 7733.2 | 20447.2 | 45945.8 |

Slowest transactions, in milliseconds, and the second they ended at: 31.6 at 30.0, 29.2 at 97.7, 24.6 at 63.9, 19.4 at 0.2, 18.1 at 0.8, 15.5 at 0.2, 15.3 at 30.0, 13.9 at 0.4, 13.9 at 1.8, 12.6 at 2.0.

| | fill | steady |
|---|---|---|
| seconds | 195.0 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 13450 MiB | 353 MiB |
| written, as Linux sent to the disk | 13476 MiB | 354 MiB |
| read from the disk | 398 MiB | 173 MiB |
| CPU seconds, all threads | 135.9 | 6.3 |
| slowest transaction, milliseconds | 54.3 | 31.6 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 7429 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.07 |
| files at the end | 229, 912 MiB |
| memory at most | 266 MiB |
| calls of merge operators | 2672536 |
| read | 247690 found, 20298 missing, digest b2add3bbbb3b1585 |
| contents | 8148070 pairs, digest 2cb6ffb79e449cd8 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 301.6 s |
| of that, counted by Linux as waiting for a disk | 40.4 s |
| CPU time, all threads | 146.3 s |
| `nvme1n1`: read, written | 897, 14072 MiB |
| speed, both ways | 52 MB/s |
| requests | 362 a second, 140 KiB each |
| busy | 22% of the time |
| queue depth while busy | 3.4 |
