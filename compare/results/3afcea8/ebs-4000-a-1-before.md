xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-4000-a-1-before.csv rate=4000 records=240000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 192777 | 104.2 | 14.8 | 1933.3 | 3473.4 | 19354.0 |
| begin | 192777 | 1.4 | 0.8 | 1.5 | 249.9 | 3107.2 |
| `get` that finds a value | 344344 | 13.7 | 2.0 | 671.7 | 999.4 | 4862.5 |
| `get` that finds none | 49267 | 4.0 | 2.7 | 25.1 | 57.3 | 2436.7 |
| scan of a prefix | 76824 | 144.2 | 21.5 | 1703.9 | 2555.9 | 7927.2 |
| buffer the writes of a record | 240000 | 1.5 | 0.7 | 7.0 | 10.5 | 278.9 |
| commit | 192777 | 18.0 | 9.5 | 116.7 | 303.1 | 18806.9 |
| in it, `apply` of a record | 239993 | 13.3 | 8.4 | 54.3 | 208.9 | 3003.2 |
| in it, `apply` that ends a cycle | 7 | 261.2 | 262.1 | 381.4 | 381.4 | 381.4 |
| in it, `publish` | 7 | 17673.8 | 17825.8 | 18527.6 | 18527.6 | 18527.6 |
| record, from arrival to commit | 240000 | 529.7 | 77.8 | 5374.0 | 21495.8 | 30921.5 |

Slowest transactions, in milliseconds, and the second they ended at: 19.4 at 32.9, 19.0 at 41.4, 18.7 at 58.3, 18.2 at 16.0, 17.8 at 7.5, 17.8 at 49.9, 16.9 at 24.4, 13.2 at 7.5, 11.4 at 41.4, 11.4 at 0.1.

| | fill | steady |
|---|---|---|
| seconds | 176.7 | 60.0 |
| received, keys and values | 3973 MiB | 209 MiB |
| written, as the program asked | 13773 MiB | 1035 MiB |
| written, as Linux sent to the disk | 13799 MiB | 1037 MiB |
| read from the disk | 327 MiB | 368 MiB |
| CPU seconds, all threads | 157.4 | 18.7 |
| slowest transaction, milliseconds | 1916.8 | 19.4 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 11953 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.97 |
| files at the end | 255, 1015 MiB |
| memory at most | 272 MiB |
| calls of merge operators | 2793200 |
| read | 594008 found, 49267 missing, digest 7717e2f24439b960 |
| contents | 8151040 pairs, digest 83d445e5d4686f12 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 244.1 s |
| of that, counted by Linux as waiting for a disk | 33.8 s |
| CPU time, all threads | 180.9 s |
| `nvme1n1`: read, written | 1068, 15106 MiB |
| speed, both ways | 69 MB/s |
| requests | 499 a second, 136 KiB each |
| busy | 31% of the time |
| queue depth while busy | 3.3 |
