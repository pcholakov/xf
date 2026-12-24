together /mnt/ebs/xf-together/store retained=200000 timeline=results-ebs/paced-60-together.csv tenants=60 table_kib=2048 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 95077 | 143.9 | 18.4 | 3080.2 | 6946.8 | 20359.7 |
| begin | 95077 | 0.2 | 0.1 | 0.3 | 0.4 | 17.9 |
| `get` that finds a value | 143465 | 19.1 | 2.5 | 835.6 | 1048.6 | 1872.9 |
| `get` that finds none | 20536 | 5.1 | 3.5 | 27.6 | 655.4 | 1020.4 |
| scan of a prefix | 32020 | 128.6 | 27.6 | 1409.0 | 2064.4 | 2970.6 |
| buffer the writes of a record | 100000 | 2.8 | 2.0 | 9.5 | 23.0 | 171.3 |
| commit | 95077 | 67.6 | 11.8 | 376.8 | 6815.7 | 20353.6 |
| in it, `apply` of a record | 99997 | 61.9 | 10.2 | 229.4 | 6815.7 | 11427.7 |
| in it, `apply` that defines a root | 3 | 1312.0 | 1212.4 | 1551.2 | 1551.2 | 1551.2 |
| in it, `publish` | 3 | 18591.5 | 18847.9 | 18847.9 | 18847.9 | 18847.9 |
| record, from arrival to commit | 100000 | 394.6 | 77.8 | 6291.5 | 11796.5 | 23249.9 |

Slowest transactions, in milliseconds, and the second they ended at: 20.4 at 30.0, 20.1 at 63.9, 19.3 at 97.7, 16.0 at 2.8, 14.2 at 1.7, 14.2 at 0.6, 12.0 at 66.2, 11.9 at 2.0, 11.4 at 67.6, 11.3 at 35.3.

| | fill | steady |
|---|---|---|
| seconds | 326.3 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 10832 MiB | 177 MiB |
| written, as Linux sent to the disk | 10921 MiB | 179 MiB |
| read from the disk | 1175 MiB | 116 MiB |
| CPU seconds, all threads | 130.3 | 6.2 |
| slowest transaction, milliseconds | 93.6 | 20.4 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 7310 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 2.05 |
| files at the end | 962, 897 MiB |
| memory at most | 339 MiB |
| calls of merge operators | 2672648 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 435.0 s |
| of that, counted by Linux as waiting for a disk | 107.3 s |
| CPU time, all threads | 141.9 s |
| `nvme1n1`: read, written | 1682, 12175 MiB |
| speed, both ways | 33 MB/s |
| requests | 409 a second, 80 KiB each |
| busy | 43% of the time |
| queue depth while busy | 1.5 |
