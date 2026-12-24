xf /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/slow-paced-xf.csv helper=1 records=400000 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 97873 | 122.8 | 32.8 | 2162.7 | 4849.7 | 11030.3 |
| begin | 97873 | 3.7 | 3.8 | 4.4 | 10.0 | 2668.0 |
| `get` that finds a value | 143465 | 19.2 | 6.3 | 786.4 | 1048.6 | 2323.5 |
| `get` that finds none | 20536 | 5.9 | 4.2 | 39.9 | 59.4 | 1054.5 |
| scan of a prefix | 32020 | 198.8 | 28.2 | 1867.8 | 2555.9 | 3450.1 |
| buffer the writes of a record | 100000 | 2.2 | 1.6 | 6.5 | 10.0 | 156.7 |
| commit | 97873 | 22.4 | 17.4 | 64.5 | 221.2 | 1082.4 |
| in it, `apply` of a record | 99997 | 20.6 | 15.6 | 60.4 | 204.8 | 1080.5 |
| in it, `apply` that ends a cycle | 3 | 273.2 | 241.7 | 357.4 | 357.4 | 357.4 |
| record, from arrival to commit | 100000 | 263.1 | 100.4 | 3211.3 | 9437.2 | 21521.7 |

Slowest transactions, in milliseconds, and the second they ended at: 11.0 at 0.5, 11.0 at 0.5, 10.1 at 0.2, 9.6 at 0.2, 9.6 at 0.2, 9.3 at 0.3, 9.0 at 0.4, 8.8 at 1.9, 8.2 at 0.8, 8.2 at 0.2.

| | fill | steady |
|---|---|---|
| seconds | 160.0 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 13414 MiB | 466 MiB |
| written, as Linux sent to the disk | 13440 MiB | 467 MiB |
| read from the disk | 418 MiB | 189 MiB |
| CPU seconds, all threads | 142.5 | 10.3 |
| slowest transaction, milliseconds | 32.5 | 11.0 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 8321 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 5.36 |
| files at the end | 249, 988 MiB |
| memory at most | 268 MiB |
| calls of merge operators | 2672749 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 267.0 s |
| of that, counted by Linux as waiting for a disk | 24.5 s |
| CPU time, all threads | 157.0 s |
| `nvme1n1`: read, written | 941, 14166 MiB |
| speed, both ways | 59 MB/s |
| requests | 416 a second, 139 KiB each |
| busy | 25% of the time |
| queue depth while busy | 3.4 |
