xf /mnt/ebs/xf-pauses/store retained=200000 helper=1 timeline=results/ebs-4000-helper1.csv batch=32 rate=4000 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 170562 | 395.8 | 14.1 | 6422.5 | 14155.8 | 42837.8 |
| begin | 170562 | 1.1 | 0.7 | 1.5 | 10.8 | 3196.4 |
| `get` that finds a value | 573967 | 13.8 | 1.6 | 639.0 | 1048.6 | 5899.0 |
| `get` that finds none | 82025 | 40.0 | 18.9 | 835.6 | 1212.4 | 2410.9 |
| scan of a prefix | 127988 | 394.5 | 44.0 | 2555.9 | 3407.9 | 9619.5 |
| buffer the writes of a record | 400000 | 1.5 | 0.7 | 7.8 | 18.4 | 247.6 |
| commit | 170562 | 29.3 | 9.5 | 294.9 | 516.1 | 34388.8 |
| in it, `apply` of a record | 399989 | 11.5 | 6.8 | 46.1 | 225.3 | 8935.8 |
| in it, `apply` that ends a cycle | 11 | 204.8 | 213.0 | 261.2 | 261.2 | 261.2 |
| in it, `publish` | 11 | 17866.4 | 17825.8 | 18636.4 | 18636.4 | 18636.4 |
| record, from arrival to commit | 400000 | 16777.3 | 1638.4 | 469762.0 | 553013.2 | 553013.2 |

Slowest transactions, in milliseconds, and the second they ended at: 42.8 at 0.8, 41.4 at 41.4, 40.7 at 0.3, 35.9 at 0.1, 35.6 at 0.9, 35.3 at 75.3, 35.0 at 7.5, 34.6 at 0.2, 34.4 at 66.8, 33.4 at 0.5.

| | fill | steady |
|---|---|---|
| seconds | 165.3 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23271 MiB | 2598 MiB |
| written, as Linux sent to the disk | 23316 MiB | 2603 MiB |
| read from the disk | 2247 MiB | 2248 MiB |
| CPU seconds, all threads | 100.3 | 24.6 |
| slowest transaction, milliseconds | 2278.0 | 42.8 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 5926 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.48 |
| files at the end | 261, 1789 MiB |
| memory at most | 256 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 278.2 s |
| of that, counted by Linux as waiting for a disk | 77.4 s |
| CPU time, all threads | 129.7 s |
| `nvme1n1`: read, written | 5614, 26347 MiB |
| speed, both ways | 120 MB/s |
| requests | 1093 a second, 108 KiB each |
| busy | 60% of the time |
| queue depth while busy | 3.0 |
