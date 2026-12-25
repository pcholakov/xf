xf /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/long-hard-xf.csv helper=1 records=8000000 batch=2 random=100

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4000000 | 333.4 | 29.2 | 3604.5 | 5767.2 | 20413.1 |
| begin | 4000000 | 0.7 | 0.5 | 1.6 | 15.6 | 2860.1 |
| `get` that finds a value | 11506971 | 28.5 | 1.5 | 884.7 | 1212.4 | 5742.9 |
| `get` that finds none | 1613036 | 9.3 | 2.4 | 28.2 | 983.0 | 3382.0 |
| scan of a prefix | 2560008 | 332.2 | 23.0 | 2752.5 | 3670.0 | 10604.7 |
| buffer the writes of a record | 8000000 | 1.3 | 0.6 | 6.7 | 18.4 | 448.6 |
| commit | 4000000 | 31.7 | 20.0 | 94.2 | 2228.2 | 20390.4 |
| in it, `apply` of a record | 7999764 | 15.2 | 7.3 | 51.2 | 999.4 | 20372.4 |
| in it, `apply` that ends a cycle | 236 | 658.7 | 233.5 | 2031.6 | 3329.7 | 3329.7 |

Slowest transactions, in milliseconds, and the second they ended at: 20.4 at 147.3, 17.3 at 1173.1, 16.0 at 1270.7, 15.0 at 181.8, 14.9 at 762.7, 14.6 at 975.3, 14.5 at 261.3, 14.2 at 959.4, 14.1 at 687.0, 13.4 at 381.4.

| | fill | steady |
|---|---|---|
| seconds | 192.7 | 1342.9 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 22559 MiB | 48408 MiB |
| written, as Linux sent to the disk | 22603 MiB | 48501 MiB |
| read from the disk | 2745 MiB | 55516 MiB |
| CPU seconds, all threads | 128.3 | 516.7 |
| slowest transaction, milliseconds | 46.2 | 20.4 |

| steady | |
|---|---|
| records a second, elapsed | 5957 |
| records a second, in the engine | 5999 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 6.97 |
| files at the end | 280, 1946 MiB |
| memory at most | 305 MiB |
| calls of merge operators | 8360678 |
| read | 19826997 found, 1613036 missing, digest cc5fb5db24664927 |
| contents | 8186514 pairs, digest 77fb7136f8f488f6 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 1549.7 s |
| of that, counted by Linux as waiting for a disk | 633.4 s |
| CPU time, all threads | 650.3 s |
| `nvme1n1`: read, written | 59597, 72332 MiB |
| speed, both ways | 89 MB/s |
| requests | 1537 a second, 57 KiB each |
| busy | 77% of the time |
| queue depth while busy | 2.1 |
