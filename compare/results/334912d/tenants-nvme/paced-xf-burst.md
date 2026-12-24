xf /mnt/nvme/xf-together/store retained=200000 timeline=results/paced-xf-burst.csv tenants=60 burst=80 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 99814 | 67.0 | 17.4 | 606.2 | 2064.4 | 8114.1 |
| begin | 99814 | 0.7 | 0.7 | 1.0 | 2.6 | 32.0 |
| `get` that finds a value | 143710 | 5.4 | 1.8 | 110.6 | 192.5 | 452.1 |
| `get` that finds none | 20298 | 2.6 | 2.2 | 17.4 | 29.7 | 200.5 |
| scan of a prefix | 31996 | 56.9 | 21.0 | 417.8 | 737.3 | 1037.0 |
| buffer the writes of a record | 100000 | 1.1 | 0.6 | 4.9 | 6.5 | 52.3 |
| commit | 99814 | 38.6 | 12.5 | 278.5 | 1966.1 | 8090.5 |
| in it, `apply` of a record | 99997 | 37.7 | 11.8 | 278.5 | 1933.3 | 4339.9 |
| in it, `apply` that ends a cycle | 3 | 3536.5 | 4063.2 | 4865.9 | 4865.9 | 4865.9 |
| in it, `publish` | 3 | 2938.5 | 2949.1 | 4032.0 | 4032.0 | 4032.0 |
| record, from arrival to commit | 100000 | 128.8 | 73.7 | 835.6 | 2687.0 | 11126.6 |

Slowest transactions, in milliseconds, and the second they ended at: 8.1 at 30.0, 6.7 at 97.7, 5.2 at 0.1, 4.6 at 63.8, 4.4 at 36.8, 4.3 at 66.8, 4.2 at 31.3, 4.1 at 62.9, 4.0 at 74.2, 3.9 at 30.0.

| | fill | steady |
|---|---|---|
| seconds | 142.6 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 13450 MiB | 353 MiB |
| written, as Linux sent to the disk | 13476 MiB | 354 MiB |
| read from the disk | 397 MiB | 173 MiB |
| CPU seconds, all threads | 134.2 | 6.1 |
| slowest transaction, milliseconds | 35.4 | 8.1 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 14961 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.07 |
| files at the end | 229, 912 MiB |
| memory at most | 268 MiB |
| calls of merge operators | 2672536 |
| read | 247690 found, 20298 missing, digest b2add3bbbb3b1585 |
| contents | 8148070 pairs, digest 2cb6ffb79e449cd8 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 246.9 s |
| of that, counted by Linux as waiting for a disk | 5.5 s |
| CPU time, all threads | 144.2 s |
| `nvme2n1`: read, written | 895, 14083 MiB |
| speed, both ways | 64 MB/s |
| requests | 665 a second, 93 KiB each |
| busy | 3% of the time |
| queue depth while busy | 5.8 |
