xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-1000-a-3-publish.csv files=0 rate=1000 records=60000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 57750 | 150.2 | 34.8 | 2818.0 | 5374.0 | 13365.8 |
| begin | 57750 | 3.3 | 4.0 | 4.6 | 7.0 | 2472.7 |
| `get` that finds a value | 86069 | 24.5 | 5.9 | 835.6 | 1146.9 | 3987.6 |
| `get` that finds none | 12333 | 6.5 | 4.9 | 43.0 | 64.5 | 899.7 |
| scan of a prefix | 19232 | 244.3 | 45.1 | 1998.8 | 3276.8 | 6213.3 |
| buffer the writes of a record | 60000 | 2.4 | 1.7 | 7.4 | 12.3 | 140.7 |
| commit | 57750 | 25.2 | 18.9 | 81.9 | 241.7 | 1377.4 |
| in it, `apply` of a record | 59999 | 23.0 | 17.4 | 71.7 | 184.3 | 1375.0 |
| in it, `apply` that ends a cycle | 1 | 323.3 | 323.3 | 323.3 | 323.3 | 323.3 |
| record, from arrival to commit | 60000 | 346.3 | 104.4 | 4456.4 | 13107.2 | 23152.9 |

Slowest transactions, in milliseconds, and the second they ended at: 13.4 at 5.8, 12.0 at 0.2, 11.3 at 0.2, 11.3 at 0.2, 11.1 at 0.5, 11.1 at 0.5, 10.9 at 0.2, 10.0 at 0.4, 9.8 at 0.5, 9.7 at 3.7.

| | fill | steady |
|---|---|---|
| seconds | 176.2 | 60.0 |
| received, keys and values | 3973 MiB | 52 MiB |
| written, as the program asked | 13414 MiB | 229 MiB |
| written, as Linux sent to the disk | 13440 MiB | 229 MiB |
| read from the disk | 415 MiB | 129 MiB |
| CPU seconds, all threads | 166.9 | 6.4 |
| slowest transaction, milliseconds | 33.9 | 13.4 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 6917 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.39 |
| files at the end | 247, 989 MiB |
| memory at most | 270 MiB |
| calls of merge operators | 2643766 |
| read | 148559 found, 12333 missing, digest 7c573cd843f86ee2 |
| contents | 8148252 pairs, digest 7a9eed9653ac000f |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 244.1 s |
| of that, counted by Linux as waiting for a disk | 25.9 s |
| CPU time, all threads | 178.1 s |
| `nvme1n1`: read, written | 954, 13918 MiB |
| speed, both ways | 64 MB/s |
| requests | 437 a second, 143 KiB each |
| busy | 27% of the time |
| queue depth while busy | 3.5 |
