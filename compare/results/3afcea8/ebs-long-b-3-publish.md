xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-long-b-3-publish.csv files=0 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 2995.3 | 2555.9 | 11796.5 | 16252.9 | 36359.7 |
| begin | 187500 | 2.4 | 1.4 | 2.4 | 344.1 | 3072.6 |
| `get` that finds a value | 8627690 | 11.4 | 1.6 | 49.2 | 983.0 | 6018.6 |
| `get` that finds none | 1212318 | 6.3 | 2.6 | 27.6 | 901.1 | 4475.5 |
| scan of a prefix | 1920032 | 159.4 | 23.0 | 1835.0 | 2883.6 | 9377.3 |
| buffer the writes of a record | 6000000 | 1.9 | 0.9 | 9.5 | 21.5 | 421.0 |
| commit | 187500 | 736.0 | 368.6 | 9437.2 | 14155.8 | 23861.5 |
| in it, `apply` of a record | 5999823 | 22.4 | 7.4 | 57.3 | 2687.0 | 17753.8 |
| in it, `apply` that ends a cycle | 177 | 490.4 | 245.8 | 1441.8 | 2639.5 | 2639.5 |

Slowest transactions, in milliseconds, and the second they ended at: 36.4 at 0.1, 33.9 at 0.2, 32.9 at 0.7, 31.7 at 0.3, 28.6 at 0.7, 28.5 at 0.2, 27.0 at 556.6, 26.9 at 1.0, 25.8 at 399.0, 25.7 at 326.8.

| | fill | steady |
|---|---|---|
| seconds | 176.7 | 566.6 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13414 MiB | 22195 MiB |
| written, as Linux sent to the disk | 13440 MiB | 22238 MiB |
| read from the disk | 416 MiB | 11431 MiB |
| CPU seconds, all threads | 165.9 | 406.3 |
| slowest transaction, milliseconds | 34.0 | 36.4 |

| steady | |
|---|---|
| records a second, elapsed | 10589 |
| records a second, in the engine | 10683 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.26 |
| files at the end | 279, 1106 MiB |
| memory at most | 300 MiB |
| calls of merge operators | 6920696 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 751.8 s |
| of that, counted by Linux as waiting for a disk | 216.1 s |
| CPU time, all threads | 577.9 s |
| `nvme1n1`: read, written | 12314, 36389 MiB |
| speed, both ways | 68 MB/s |
| requests | 1003 a second, 66 KiB each |
| busy | 57% of the time |
| queue depth while busy | 2.2 |
