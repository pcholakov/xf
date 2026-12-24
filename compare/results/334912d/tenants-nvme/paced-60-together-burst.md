together /mnt/nvme/xf-together/store retained=200000 timeline=results/paced-60-together-burst.csv tenants=60 burst=80 table_kib=2048 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 99958 | 64.4 | 17.9 | 983.0 | 1703.9 | 6594.9 |
| begin | 99958 | 0.2 | 0.1 | 0.3 | 0.4 | 19.2 |
| `get` that finds a value | 143710 | 7.6 | 2.2 | 131.1 | 385.0 | 530.5 |
| `get` that finds none | 20298 | 2.8 | 2.3 | 16.4 | 34.8 | 372.8 |
| scan of a prefix | 31996 | 53.3 | 21.5 | 475.1 | 770.0 | 953.3 |
| buffer the writes of a record | 100000 | 2.5 | 1.9 | 8.7 | 12.3 | 222.7 |
| commit | 99958 | 33.2 | 11.5 | 208.9 | 1540.1 | 6586.0 |
| in it, `apply` of a record | 99997 | 31.3 | 9.7 | 204.8 | 1540.1 | 2371.9 |
| in it, `apply` that defines a root | 3 | 1339.1 | 1310.7 | 1438.4 | 1438.4 | 1438.4 |
| in it, `publish` | 3 | 4926.4 | 5242.9 | 5273.9 | 5273.9 | 5273.9 |
| record, from arrival to commit | 100000 | 124.9 | 73.7 | 1081.3 | 1802.2 | 6672.5 |

Slowest transactions, in milliseconds, and the second they ended at: 6.6 at 30.0, 6.6 at 63.9, 5.7 at 97.7, 2.4 at 2.6, 2.4 at 35.1, 2.4 at 34.5, 2.4 at 13.7, 2.4 at 0.1, 2.3 at 30.8, 2.3 at 0.2.

| | fill | steady |
|---|---|---|
| seconds | 150.5 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 10832 MiB | 181 MiB |
| written, as Linux sent to the disk | 10921 MiB | 182 MiB |
| read from the disk | 1185 MiB | 117 MiB |
| CPU seconds, all threads | 125.4 | 5.4 |
| slowest transaction, milliseconds | 34.9 | 6.6 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 15523 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 2.10 |
| files at the end | 965, 896 MiB |
| memory at most | 344 MiB |
| calls of merge operators | 2672536 |
| read | 247690 found, 20298 missing, digest b2add3bbbb3b1585 |
| contents | 8148070 pairs, digest 2cb6ffb79e449cd8 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 256.1 s |
| of that, counted by Linux as waiting for a disk | 9.4 s |
| CPU time, all threads | 135.9 s |
| `nvme2n1`: read, written | 1696, 12259 MiB |
| speed, both ways | 57 MB/s |
| requests | 871 a second, 64 KiB each |
| busy | 6% of the time |
| queue depth while busy | 1.6 |
