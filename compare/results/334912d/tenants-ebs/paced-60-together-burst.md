together /mnt/ebs/xf-together/store retained=200000 timeline=results-ebs/paced-60-together-burst.csv tenants=60 burst=80 table_kib=2048 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 94638 | 164.7 | 37.9 | 3407.9 | 6946.8 | 19421.4 |
| begin | 94638 | 0.3 | 0.4 | 0.4 | 0.7 | 1.4 |
| `get` that finds a value | 143710 | 23.7 | 9.7 | 884.7 | 1081.3 | 3288.9 |
| `get` that finds none | 20298 | 5.4 | 3.7 | 33.8 | 51.2 | 1007.3 |
| scan of a prefix | 31996 | 133.2 | 23.6 | 1572.9 | 2359.3 | 6418.2 |
| buffer the writes of a record | 100000 | 5.2 | 4.7 | 10.8 | 16.9 | 289.4 |
| commit | 94638 | 76.7 | 20.5 | 434.2 | 6815.7 | 19398.8 |
| in it, `apply` of a record | 99997 | 68.9 | 17.4 | 233.5 | 6684.7 | 10918.0 |
| in it, `apply` that defines a root | 3 | 1383.1 | 1409.0 | 1473.4 | 1473.4 | 1473.4 |
| in it, `publish` | 3 | 17188.1 | 17825.8 | 18010.6 | 18010.6 | 18010.6 |
| record, from arrival to commit | 100000 | 426.5 | 106.5 | 6422.5 | 11010.0 | 22515.2 |

Slowest transactions, in milliseconds, and the second they ended at: 19.4 at 30.0, 18.7 at 63.9, 17.7 at 97.7, 11.6 at 0.8, 10.9 at 34.5, 9.4 at 30.8, 9.2 at 36.7, 8.9 at 48.1, 8.9 at 70.0, 8.8 at 35.1.

| | fill | steady |
|---|---|---|
| seconds | 323.7 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 10832 MiB | 181 MiB |
| written, as Linux sent to the disk | 10921 MiB | 182 MiB |
| read from the disk | 1178 MiB | 117 MiB |
| CPU seconds, all threads | 130.1 | 8.5 |
| slowest transaction, milliseconds | 92.6 | 19.4 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 6414 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 2.10 |
| files at the end | 965, 896 MiB |
| memory at most | 343 MiB |
| calls of merge operators | 2672536 |
| read | 247690 found, 20298 missing, digest b2add3bbbb3b1585 |
| contents | 8148070 pairs, digest 2cb6ffb79e449cd8 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 432.3 s |
| of that, counted by Linux as waiting for a disk | 108.8 s |
| CPU time, all threads | 144.0 s |
| `nvme1n1`: read, written | 1689, 12180 MiB |
| speed, both ways | 34 MB/s |
| requests | 412 a second, 80 KiB each |
| busy | 43% of the time |
| queue depth while busy | 1.5 |
