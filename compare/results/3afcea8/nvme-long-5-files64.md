xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-long-5-files64.csv files=64 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 1673.3 | 1474.6 | 5374.0 | 7995.4 | 11634.1 |
| begin | 187500 | 2.7 | 1.3 | 2.7 | 376.8 | 3460.2 |
| `get` that finds a value | 8627690 | 6.2 | 1.6 | 44.0 | 409.6 | 4128.5 |
| `get` that finds none | 1212318 | 3.9 | 2.5 | 26.6 | 360.4 | 3380.6 |
| scan of a prefix | 1920032 | 69.6 | 21.5 | 639.0 | 1015.8 | 6437.5 |
| buffer the writes of a record | 6000000 | 1.8 | 0.9 | 8.7 | 19.5 | 311.4 |
| commit | 187500 | 590.7 | 376.8 | 4063.2 | 6684.7 | 9343.4 |
| in it, `apply` of a record | 5999823 | 17.9 | 7.8 | 63.5 | 1376.3 | 7370.6 |
| in it, `apply` that ends a cycle | 177 | 290.1 | 245.8 | 688.1 | 998.3 | 998.3 |

Slowest transactions, in milliseconds, and the second they ended at: 11.6 at 292.9, 11.5 at 313.1, 11.4 at 203.9, 11.4 at 235.4, 11.0 at 258.0, 10.9 at 202.2, 10.7 at 127.8, 10.7 at 217.0, 10.6 at 302.4, 10.5 at 280.4.

| | fill | steady |
|---|---|---|
| seconds | 121.5 | 318.6 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13414 MiB | 22195 MiB |
| written, as Linux sent to the disk | 13440 MiB | 22238 MiB |
| read from the disk | 407 MiB | 10262 MiB |
| CPU seconds, all threads | 160.8 | 393.1 |
| slowest transaction, milliseconds | 22.9 | 11.6 |

| steady | |
|---|---|
| records a second, elapsed | 18833 |
| records a second, in the engine | 19124 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.26 |
| files at the end | 279, 1106 MiB |
| memory at most | 301 MiB |
| calls of merge operators | 6920696 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 445.0 s |
| of that, counted by Linux as waiting for a disk | 33.1 s |
| CPU time, all threads | 559.1 s |
| `nvme2n1`: read, written | 11146, 36385 MiB |
| speed, both ways | 112 MB/s |
| requests | 1841 a second, 59 KiB each |
| busy | 20% of the time |
| queue depth while busy | 1.9 |
