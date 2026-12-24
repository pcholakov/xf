xf /mnt/nvme/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/nvme-long-c-5-files64.csv files=64 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 1598.7 | 1376.3 | 5242.9 | 7602.2 | 10756.4 |
| begin | 187500 | 2.5 | 1.3 | 2.5 | 360.4 | 3060.2 |
| `get` that finds a value | 8627690 | 5.8 | 1.6 | 42.0 | 385.0 | 3873.0 |
| `get` that finds none | 1212318 | 3.6 | 2.3 | 25.6 | 327.7 | 3028.6 |
| scan of a prefix | 1920032 | 64.8 | 19.5 | 589.8 | 950.3 | 6041.3 |
| buffer the writes of a record | 6000000 | 1.8 | 0.9 | 8.7 | 19.5 | 399.9 |
| commit | 187500 | 587.4 | 352.3 | 4063.2 | 6422.5 | 9313.3 |
| in it, `apply` of a record | 5999823 | 17.8 | 7.2 | 61.4 | 1409.0 | 6990.2 |
| in it, `apply` that ends a cycle | 177 | 280.9 | 237.6 | 802.8 | 848.1 | 848.1 |

Slowest transactions, in milliseconds, and the second they ended at: 10.8 at 279.9, 10.5 at 177.5, 10.3 at 203.0, 10.2 at 151.8, 10.2 at 0.0, 10.0 at 289.0, 9.9 at 249.4, 9.9 at 282.3, 9.9 at 144.7, 9.7 at 108.3.

| | fill | steady |
|---|---|---|
| seconds | 119.4 | 304.4 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13414 MiB | 22193 MiB |
| written, as Linux sent to the disk | 13440 MiB | 22235 MiB |
| read from the disk | 410 MiB | 10198 MiB |
| CPU seconds, all threads | 157.0 | 379.4 |
| slowest transaction, milliseconds | 21.2 | 10.8 |

| steady | |
|---|---|
| records a second, elapsed | 19709 |
| records a second, in the engine | 20017 |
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
| time | 428.7 s |
| of that, counted by Linux as waiting for a disk | 30.1 s |
| CPU time, all threads | 541.5 s |
| `nvme2n1`: read, written | 11085, 36378 MiB |
| speed, both ways | 116 MB/s |
| requests | 1904 a second, 60 KiB each |
| busy | 20% of the time |
| queue depth while busy | 2.0 |
