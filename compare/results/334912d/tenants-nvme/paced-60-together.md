together /mnt/nvme/xf-together/store retained=200000 timeline=results/paced-60-together.csv tenants=60 table_kib=2048 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 99951 | 79.4 | 35.8 | 819.2 | 1703.9 | 6270.8 |
| begin | 99951 | 0.3 | 0.3 | 0.4 | 0.6 | 2.0 |
| `get` that finds a value | 143465 | 12.0 | 9.5 | 151.6 | 360.4 | 488.0 |
| `get` that finds none | 20536 | 5.8 | 4.0 | 41.0 | 124.9 | 395.0 |
| scan of a prefix | 32020 | 47.8 | 21.5 | 393.2 | 720.9 | 1090.8 |
| buffer the writes of a record | 100000 | 5.0 | 4.6 | 10.0 | 14.3 | 173.0 |
| commit | 99951 | 40.4 | 18.9 | 213.0 | 1572.9 | 6248.4 |
| in it, `apply` of a record | 99997 | 37.2 | 15.6 | 208.9 | 1540.1 | 2431.7 |
| in it, `apply` that defines a root | 3 | 1268.8 | 1245.2 | 1378.5 | 1378.5 | 1378.5 |
| in it, `publish` | 3 | 4895.6 | 4849.7 | 5058.7 | 5058.7 | 5058.7 |
| record, from arrival to commit | 100000 | 147.7 | 102.4 | 950.3 | 1835.0 | 6338.1 |

Slowest transactions, in milliseconds, and the second they ended at: 6.3 at 63.8, 6.2 at 30.0, 6.1 at 97.7, 3.6 at 2.1, 2.8 at 2.8, 2.7 at 1.7, 2.6 at 0.4, 2.5 at 0.1, 2.5 at 67.6, 2.4 at 36.8.

| | fill | steady |
|---|---|---|
| seconds | 149.2 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 10832 MiB | 177 MiB |
| written, as Linux sent to the disk | 10921 MiB | 179 MiB |
| read from the disk | 1186 MiB | 116 MiB |
| CPU seconds, all threads | 125.2 | 8.0 |
| slowest transaction, milliseconds | 35.6 | 6.3 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 12605 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 2.05 |
| files at the end | 962, 897 MiB |
| memory at most | 340 MiB |
| calls of merge operators | 2672648 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 254.8 s |
| of that, counted by Linux as waiting for a disk | 8.9 s |
| CPU time, all threads | 138.3 s |
| `nvme2n1`: read, written | 1693, 12255 MiB |
| speed, both ways | 57 MB/s |
| requests | 874 a second, 64 KiB each |
| busy | 5% of the time |
| queue depth while busy | 1.8 |
