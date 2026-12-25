xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-long-3-publish.csv files=0 records=6000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 187500 | 3002.8 | 2555.9 | 11796.5 | 16515.1 | 39426.0 |
| begin | 187500 | 2.5 | 1.4 | 2.8 | 368.6 | 3270.3 |
| `get` that finds a value | 8627690 | 11.5 | 1.7 | 51.2 | 966.7 | 5793.3 |
| `get` that finds none | 1212318 | 6.4 | 2.7 | 28.2 | 901.1 | 4245.7 |
| scan of a prefix | 1920032 | 158.5 | 23.6 | 1802.2 | 2883.6 | 8990.1 |
| buffer the writes of a record | 6000000 | 1.9 | 0.9 | 9.5 | 21.5 | 343.7 |
| commit | 187500 | 749.0 | 376.8 | 9699.3 | 14155.8 | 24165.9 |
| in it, `apply` of a record | 5999823 | 22.8 | 7.8 | 60.4 | 2687.0 | 16864.8 |
| in it, `apply` that ends a cycle | 177 | 493.0 | 249.9 | 1441.8 | 1546.7 | 1546.7 |

Slowest transactions, in milliseconds, and the second they ended at: 39.4 at 0.1, 35.1 at 0.2, 33.3 at 0.3, 30.9 at 0.7, 29.5 at 0.7, 27.4 at 0.2, 26.0 at 331.8, 25.9 at 200.0, 24.5 at 433.9, 23.5 at 433.6.

| | fill | steady |
|---|---|---|
| seconds | 175.8 | 568.2 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 13414 MiB | 22193 MiB |
| written, as Linux sent to the disk | 13440 MiB | 22235 MiB |
| read from the disk | 418 MiB | 11452 MiB |
| CPU seconds, all threads | 166.9 | 412.6 |
| slowest transaction, milliseconds | 34.2 | 39.4 |

| steady | |
|---|---|
| records a second, elapsed | 10559 |
| records a second, in the engine | 10657 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.26 |
| files at the end | 279, 1106 MiB |
| memory at most | 302 MiB |
| calls of merge operators | 6920696 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 752.5 s |
| of that, counted by Linux as waiting for a disk | 200.7 s |
| CPU time, all threads | 585.1 s |
| `nvme1n1`: read, written | 12335, 36389 MiB |
| speed, both ways | 68 MB/s |
| requests | 1004 a second, 66 KiB each |
| busy | 57% of the time |
| queue depth while busy | 2.2 |
