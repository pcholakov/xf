xf /mnt/ebs/xf-pauses/store retained=200000 helper=1 timeline=results/ebs-1000-helper1.csv batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 90867 | 242.1 | 31.7 | 3997.7 | 6422.5 | 26398.6 |
| begin | 90867 | 3.4 | 3.8 | 4.2 | 9.7 | 5417.9 |
| `get` that finds a value | 143465 | 25.6 | 5.8 | 917.5 | 1638.4 | 3793.5 |
| `get` that finds none | 20536 | 37.1 | 23.0 | 770.0 | 1081.3 | 2767.8 |
| scan of a prefix | 32020 | 465.4 | 53.2 | 2687.0 | 3473.4 | 6595.0 |
| buffer the writes of a record | 100000 | 2.1 | 1.5 | 6.8 | 12.5 | 345.3 |
| commit | 90867 | 23.4 | 16.4 | 75.8 | 200.7 | 21089.0 |
| in it, `apply` of a record | 99997 | 19.6 | 14.3 | 61.4 | 303.1 | 8667.5 |
| in it, `apply` that ends a cycle | 3 | 270.4 | 258.0 | 320.5 | 320.5 | 320.5 |
| in it, `publish` | 3 | 18822.3 | 19130.1 | 19130.1 | 19130.1 | 19130.1 |
| record, from arrival to commit | 100000 | 654.0 | 124.9 | 6553.6 | 27263.0 | 44271.6 |

Slowest transactions, in milliseconds, and the second they ended at: 26.4 at 1.9, 26.0 at 0.3, 23.6 at 97.7, 22.0 at 30.0, 21.4 at 97.8, 19.5 at 30.0, 19.2 at 97.7, 18.8 at 63.9, 17.3 at 1.9, 16.1 at 0.8.

| | fill | steady |
|---|---|---|
| seconds | 165.7 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 23273 MiB | 864 MiB |
| written, as Linux sent to the disk | 23318 MiB | 866 MiB |
| read from the disk | 2250 MiB | 664 MiB |
| CPU seconds, all threads | 101.4 | 9.7 |
| slowest transaction, milliseconds | 2352.0 | 26.4 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 4546 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 9.96 |
| files at the end | 251, 1708 MiB |
| memory at most | 253 MiB |
| calls of merge operators | 2672873 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 278.3 s |
| of that, counted by Linux as waiting for a disk | 53.9 s |
| CPU time, all threads | 115.9 s |
| `nvme1n1`: read, written | 4027, 24582 MiB |
| speed, both ways | 108 MB/s |
| requests | 806 a second, 131 KiB each |
| busy | 44% of the time |
| queue depth while busy | 3.5 |
