xf /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/slow-paced-xf.csv helper=1 records=400000 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 99963 | 47.1 | 12.5 | 819.2 | 1605.6 | 2650.7 |
| begin | 99963 | 0.9 | 0.7 | 1.2 | 4.5 | 2198.7 |
| `get` that finds a value | 143465 | 6.7 | 1.7 | 116.7 | 376.8 | 605.4 |
| `get` that finds none | 20536 | 2.8 | 2.2 | 20.0 | 48.1 | 372.9 |
| scan of a prefix | 32020 | 71.5 | 25.1 | 688.1 | 917.5 | 1485.1 |
| buffer the writes of a record | 100000 | 1.1 | 0.5 | 5.4 | 7.2 | 349.7 |
| commit | 99963 | 12.0 | 7.9 | 46.1 | 196.6 | 2646.2 |
| in it, `apply` of a record | 99997 | 11.4 | 7.3 | 44.0 | 196.6 | 2644.2 |
| in it, `apply` that ends a cycle | 3 | 194.9 | 172.0 | 245.0 | 245.0 | 245.0 |
| record, from arrival to commit | 100000 | 105.0 | 69.6 | 901.1 | 1736.7 | 3048.7 |

Slowest transactions, in milliseconds, and the second they ended at: 2.7 at 27.9, 2.5 at 0.4, 2.5 at 0.2, 2.4 at 0.7, 2.4 at 0.2, 2.3 at 0.0, 2.2 at 0.2, 2.2 at 95.7, 2.2 at 0.3, 2.2 at 6.3.

| | fill | steady |
|---|---|---|
| seconds | 106.6 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 13414 MiB | 466 MiB |
| written, as Linux sent to the disk | 13440 MiB | 467 MiB |
| read from the disk | 422 MiB | 193 MiB |
| CPU seconds, all threads | 138.2 | 6.9 |
| slowest transaction, milliseconds | 19.6 | 2.7 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 21225 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 5.36 |
| files at the end | 249, 988 MiB |
| memory at most | 271 MiB |
| calls of merge operators | 2672749 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 210.7 s |
| of that, counted by Linux as waiting for a disk | 3.6 s |
| CPU time, all threads | 148.8 s |
| `nvme2n1`: read, written | 950, 14163 MiB |
| speed, both ways | 75 MB/s |
| requests | 792 a second, 93 KiB each |
| busy | 4% of the time |
| queue depth while busy | 4.9 |
