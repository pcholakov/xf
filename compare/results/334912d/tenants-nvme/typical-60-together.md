together /mnt/nvme/xf-together/store retained=200000 timeline=results/typical-60-together.csv tenants=60 table_kib=2048 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 122.8 | 35.8 | 1212.4 | 1933.3 | 6667.5 |
| begin | 200000 | 0.1 | 0.1 | 0.3 | 0.3 | 18.5 |
| `get` that finds a value | 573967 | 5.1 | 1.7 | 100.4 | 278.5 | 552.1 |
| `get` that finds none | 82025 | 2.9 | 2.3 | 22.0 | 56.3 | 368.5 |
| scan of a prefix | 127988 | 40.5 | 13.1 | 344.1 | 589.8 | 958.3 |
| buffer the writes of a record | 400000 | 1.8 | 1.4 | 6.5 | 15.9 | 44.8 |
| commit | 200000 | 77.3 | 19.5 | 1146.9 | 1802.2 | 6663.8 |
| in it, `apply` of a record | 399989 | 37.5 | 8.7 | 458.8 | 1474.6 | 3038.7 |
| in it, `apply` that defines a root | 11 | 1129.8 | 1146.9 | 1233.7 | 1233.7 | 1233.7 |
| in it, `publish` | 11 | 4679.1 | 4718.6 | 5451.6 | 5451.6 | 5451.6 |

Slowest transactions, in milliseconds, and the second they ended at: 6.7 at 17.0, 6.4 at 19.5, 6.3 at 8.2, 6.2 at 1.5, 6.1 at 9.8, 5.9 at 22.4, 5.8 at 14.0, 5.6 at 6.5, 5.6 at 3.2, 5.4 at 4.8.

| | fill | steady |
|---|---|---|
| seconds | 146.4 | 24.9 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10832 MiB | 1200 MiB |
| written, as Linux sent to the disk | 10921 MiB | 1210 MiB |
| read from the disk | 1186 MiB | 652 MiB |
| CPU seconds, all threads | 122.5 | 19.6 |
| slowest transaction, milliseconds | 33.6 | 6.7 |

| steady | |
|---|---|
| records a second, elapsed | 16073 |
| records a second, in the engine | 16286 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 3.48 |
| files at the end | 1142, 1065 MiB |
| memory at most | 328 MiB |
| calls of merge operators | 2888764 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 177.0 s |
| of that, counted by Linux as waiting for a disk | 10.4 s |
| CPU time, all threads | 147.2 s |
| `nvme2n1`: read, written | 2324, 13382 MiB |
| speed, both ways | 93 MB/s |
| requests | 1497 a second, 61 KiB each |
| busy | 10% of the time |
| queue depth while busy | 1.7 |
