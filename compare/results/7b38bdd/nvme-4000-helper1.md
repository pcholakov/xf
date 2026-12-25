xf /mnt/nvme/xf-pauses/store retained=200000 helper=1 timeline=results/nvme-4000-helper1.csv batch=32 rate=4000 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 363552 | 69.9 | 12.8 | 999.4 | 1736.7 | 9878.0 |
| begin | 363552 | 0.9 | 0.6 | 1.1 | 7.0 | 4037.7 |
| `get` that finds a value | 573967 | 6.7 | 1.6 | 120.8 | 376.8 | 5634.6 |
| `get` that finds none | 82025 | 22.1 | 17.9 | 172.0 | 417.8 | 911.8 |
| scan of a prefix | 127988 | 111.9 | 35.8 | 770.0 | 1114.1 | 7893.0 |
| buffer the writes of a record | 400000 | 1.2 | 0.6 | 5.9 | 8.4 | 133.7 |
| commit | 363552 | 12.9 | 7.6 | 61.4 | 143.4 | 9702.1 |
| in it, `apply` of a record | 399989 | 11.0 | 6.7 | 44.0 | 229.4 | 4809.4 |
| in it, `apply` that ends a cycle | 11 | 197.4 | 192.5 | 273.5 | 273.5 | 273.5 |
| in it, `publish` | 11 | 3685.0 | 3538.9 | 4589.6 | 4589.6 | 4589.6 |
| record, from arrival to commit | 400000 | 217.7 | 69.6 | 1998.8 | 9961.5 | 18722.8 |

Slowest transactions, in milliseconds, and the second they ended at: 9.9 at 49.9, 9.7 at 16.0, 9.6 at 75.3, 9.6 at 40.9, 9.5 at 0.5, 9.1 at 16.0, 9.1 at 41.4, 8.6 at 32.9, 8.6 at 83.7, 8.5 at 7.5.

| | fill | steady |
|---|---|---|
| seconds | 78.5 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23286 MiB | 2583 MiB |
| written, as Linux sent to the disk | 23330 MiB | 2588 MiB |
| read from the disk | 2255 MiB | 2196 MiB |
| CPU seconds, all threads | 99.4 | 22.6 |
| slowest transaction, milliseconds | 626.4 | 9.9 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 15730 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.44 |
| files at the end | 261, 1789 MiB |
| memory at most | 251 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 183.7 s |
| of that, counted by Linux as waiting for a disk | 10.3 s |
| CPU time, all threads | 126.2 s |
| `nvme2n1`: read, written | 5586, 26320 MiB |
| speed, both ways | 182 MB/s |
| requests | 2204 a second, 81 KiB each |
| busy | 13% of the time |
| queue depth while busy | 3.9 |
