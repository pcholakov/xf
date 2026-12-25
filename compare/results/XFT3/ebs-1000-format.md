xf /mnt/ebs/xf-pauses-e/store retained=200000 helper=1 batch=32 timeline=results/ebs-1000-format.csv rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 98079 | 117.6 | 30.7 | 2064.4 | 3145.7 | 18495.3 |
| begin | 98079 | 3.7 | 3.7 | 4.1 | 9.7 | 2641.0 |
| `get` that finds a value | 143465 | 22.6 | 5.9 | 884.7 | 1081.3 | 2269.2 |
| `get` that finds none | 20536 | 5.7 | 3.9 | 38.9 | 67.6 | 1026.8 |
| scan of a prefix | 32020 | 170.9 | 25.1 | 1867.8 | 2555.9 | 4675.0 |
| buffer the writes of a record | 100000 | 2.2 | 1.5 | 6.3 | 9.5 | 365.7 |
| commit | 98079 | 21.7 | 16.1 | 60.4 | 135.2 | 18482.9 |
| in it, `apply` of a record | 99997 | 19.6 | 14.8 | 59.4 | 204.8 | 7878.4 |
| in it, `apply` that ends a cycle | 3 | 244.4 | 229.4 | 281.4 | 281.4 | 281.4 |
| in it, `publish` | 3 | 17773.2 | 18198.9 | 18198.9 | 18198.9 | 18198.9 |
| record, from arrival to commit | 100000 | 230.4 | 98.3 | 2293.8 | 4980.7 | 26723.0 |

Slowest transactions, in milliseconds, and the second they ended at: 18.5 at 30.0, 18.1 at 63.9, 17.5 at 97.7, 9.1 at 30.0, 7.9 at 63.9, 7.1 at 97.7, 5.0 at 5.6, 4.9 at 11.4, 4.9 at 22.8, 4.9 at 90.3.

| | fill | steady |
|---|---|---|
| seconds | 159.4 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 13773 MiB | 527 MiB |
| written, as Linux sent to the disk | 13799 MiB | 528 MiB |
| read from the disk | 322 MiB | 171 MiB |
| CPU seconds, all threads | 134.2 | 10.3 |
| slowest transaction, milliseconds | 1779.8 | 18.5 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 8667 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 6.06 |
| files at the end | 251, 1005 MiB |
| memory at most | 270 MiB |
| calls of merge operators | 2672873 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 266.1 s |
| of that, counted by Linux as waiting for a disk | 28.1 s |
| CPU time, all threads | 148.4 s |
| `nvme1n1`: read, written | 859, 14595 MiB |
| speed, both ways | 61 MB/s |
| requests | 413 a second, 144 KiB each |
| busy | 25% of the time |
| queue depth while busy | 3.6 |
