xf /mnt/ebs/xf-compare/store retained=200000 timeline=results-after/ebs/busy-xf.csv records=400000 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 1662.5 | 1114.1 | 8650.8 | 27787.3 | 108381.5 |
| begin | 50000 | 1.9 | 1.8 | 4.2 | 19.5 | 111.4 |
| `get` that finds a value | 573967 | 18.9 | 2.0 | 770.0 | 1081.3 | 3019.2 |
| `get` that finds none | 82025 | 47.2 | 17.9 | 933.9 | 1310.7 | 2214.1 |
| scan of a prefix | 127988 | 369.2 | 44.0 | 2555.9 | 3407.9 | 8224.2 |
| buffer the writes of a record | 400000 | 1.8 | 0.9 | 7.8 | 20.5 | 650.4 |
| commit | 50000 | 407.3 | 92.2 | 3407.9 | 26738.7 | 106661.6 |
| in it, `apply` of a record | 399989 | 47.6 | 9.2 | 901.1 | 1867.8 | 38411.5 |
| in it, `apply` that ends a cycle | 11 | 77699.8 | 77594.6 | 80661.9 | 80661.9 | 80661.9 |
| in it, `publish` | 11 | 24554.4 | 24641.5 | 26630.3 | 26630.3 | 26630.3 |

Slowest transactions, in milliseconds, and the second they ended at: 108.4 at 5.2, 107.7 at 42.2, 106.7 at 69.1, 104.1 at 13.4, 103.4 at 34.6, 103.1 at 27.1, 102.8 at 49.5, 102.7 at 76.3, 101.2 at 19.9, 100.1 at 62.5.

| | fill | steady |
|---|---|---|
| seconds | 170.0 | 83.5 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23587 MiB | 2276 MiB |
| written, as Linux sent to the disk | 23594 MiB | 2276 MiB |
| read from the disk | 2830 MiB | 2148 MiB |
| CPU seconds, all threads | 120.8 | 26.6 |
| slowest transaction, milliseconds | 97.3 | 108.4 |

| steady | |
|---|---|
| records a second, elapsed | 4790 |
| records a second, in the engine | 4812 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.54 |
| files at the end | 1765 MiB |
| memory at most | 297 MiB |
| calls of merge operators | 4954607 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 266.3 s |
| of that, counted by Linux as waiting for a disk | 82.4 s |
| CPU time, all threads | 151.9 s |
| `nvme1n1`: read, written | 6090, 26031 MiB |
| speed, both ways | 126 MB/s |
| requests | 981 a second, 126 KiB each |
| busy | 42% of the time |
| queue depth while busy | 4.1 |
