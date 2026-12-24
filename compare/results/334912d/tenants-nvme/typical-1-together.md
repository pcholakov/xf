together /mnt/nvme/xf-together/store retained=200000 timeline=results/typical-1-together.csv tenants=1 table_kib=2048 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 135.0 | 39.9 | 1278.0 | 1933.3 | 6768.4 |
| begin | 200000 | 0.0 | 0.0 | 0.1 | 0.1 | 14.0 |
| `get` that finds a value | 573967 | 5.6 | 1.5 | 110.6 | 311.3 | 619.7 |
| `get` that finds none | 82025 | 2.8 | 2.2 | 17.9 | 112.6 | 420.8 |
| scan of a prefix | 127988 | 48.8 | 14.8 | 376.8 | 688.1 | 1230.9 |
| buffer the writes of a record | 400000 | 1.6 | 1.1 | 6.1 | 15.4 | 156.6 |
| commit | 200000 | 83.3 | 23.0 | 1179.6 | 1736.7 | 6750.1 |
| in it, `apply` of a record | 399989 | 40.9 | 10.5 | 368.6 | 1441.8 | 3016.6 |
| in it, `apply` that defines a root | 11 | 1980.0 | 1998.8 | 2235.1 | 2235.1 | 2235.1 |
| in it, `publish` | 11 | 4208.5 | 4325.4 | 4694.1 | 4694.1 | 4694.1 |

Slowest transactions, in milliseconds, and the second they ended at: 6.8 at 4.2, 6.7 at 15.5, 6.6 at 6.4, 6.6 at 1.9, 6.6 at 25.1, 6.5 at 20.4, 6.3 at 13.1, 6.3 at 8.7, 6.1 at 10.9, 5.9 at 22.8.

| | fill | steady |
|---|---|---|
| seconds | 160.1 | 27.3 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13176 MiB | 1398 MiB |
| written, as Linux sent to the disk | 13275 MiB | 1408 MiB |
| read from the disk | 413 MiB | 635 MiB |
| CPU seconds, all threads | 136.5 | 21.3 |
| slowest transaction, milliseconds | 45.8 | 6.8 |

| steady | |
|---|---|
| records a second, elapsed | 14639 |
| records a second, in the engine | 14816 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.05 |
| files at the end | 1042, 1057 MiB |
| memory at most | 368 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 192.2 s |
| of that, counted by Linux as waiting for a disk | 11.0 s |
| CPU time, all threads | 162.0 s |
| `nvme2n1`: read, written | 1542, 15737 MiB |
| speed, both ways | 94 MB/s |
| requests | 1502 a second, 61 KiB each |
| busy | 9% of the time |
| queue depth while busy | 1.9 |
