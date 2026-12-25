xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-1000-b-3-publish.csv files=0 rate=1000 records=60000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 57606 | 151.2 | 32.3 | 2949.1 | 5242.9 | 11523.0 |
| begin | 57606 | 2.9 | 4.0 | 4.9 | 9.0 | 576.9 |
| `get` that finds a value | 86069 | 24.6 | 4.0 | 852.0 | 1179.6 | 3369.0 |
| `get` that finds none | 12333 | 6.3 | 4.6 | 41.0 | 69.6 | 1011.5 |
| scan of a prefix | 19232 | 253.0 | 44.0 | 2064.4 | 3080.2 | 5818.9 |
| buffer the writes of a record | 60000 | 2.2 | 1.7 | 7.2 | 11.8 | 142.6 |
| commit | 57606 | 23.4 | 17.9 | 77.8 | 225.3 | 1812.0 |
| in it, `apply` of a record | 59999 | 21.3 | 16.1 | 69.6 | 180.2 | 1809.9 |
| in it, `apply` that ends a cycle | 1 | 358.9 | 358.9 | 358.9 | 358.9 | 358.9 |
| record, from arrival to commit | 60000 | 341.8 | 100.4 | 4325.4 | 11010.0 | 21460.1 |

Slowest transactions, in milliseconds, and the second they ended at: 11.5 at 0.2, 11.0 at 0.5, 10.7 at 0.2, 10.5 at 0.2, 10.5 at 0.8, 9.6 at 0.5, 9.2 at 0.2, 8.3 at 5.6, 8.1 at 0.9, 8.1 at 5.8.

| | fill | steady |
|---|---|---|
| seconds | 176.1 | 60.0 |
| received, keys and values | 3973 MiB | 52 MiB |
| written, as the program asked | 13414 MiB | 229 MiB |
| written, as Linux sent to the disk | 13440 MiB | 229 MiB |
| read from the disk | 419 MiB | 130 MiB |
| CPU seconds, all threads | 165.5 | 6.1 |
| slowest transaction, milliseconds | 40.6 | 11.5 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 6890 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.39 |
| files at the end | 247, 989 MiB |
| memory at most | 276 MiB |
| calls of merge operators | 2643766 |
| read | 148559 found, 12333 missing, digest 7c573cd843f86ee2 |
| contents | 8148252 pairs, digest 7a9eed9653ac000f |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 243.9 s |
| of that, counted by Linux as waiting for a disk | 27.1 s |
| CPU time, all threads | 176.4 s |
| `nvme1n1`: read, written | 960, 13918 MiB |
| speed, both ways | 64 MB/s |
| requests | 439 a second, 142 KiB each |
| busy | 27% of the time |
| queue depth while busy | 3.4 |
