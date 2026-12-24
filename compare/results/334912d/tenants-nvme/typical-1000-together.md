together /mnt/nvme/xf-together/store retained=200000 timeline=results/typical-1000-together.csv tenants=1000 table_kib=2048 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 567.0 | 34.8 | 3538.9 | 4456.4 | 25250.4 |
| begin | 200000 | 1.7 | 1.4 | 3.8 | 15.1 | 31.1 |
| `get` that finds a value | 573967 | 12.8 | 2.0 | 147.5 | 385.0 | 685.2 |
| `get` that finds none | 82025 | 3.3 | 1.9 | 20.0 | 159.7 | 471.6 |
| scan of a prefix | 127988 | 58.8 | 9.7 | 385.0 | 671.7 | 987.0 |
| buffer the writes of a record | 400000 | 2.4 | 1.9 | 8.1 | 17.4 | 452.5 |
| commit | 200000 | 484.8 | 20.0 | 3342.3 | 3932.2 | 25226.6 |
| in it, `apply` of a record | 399989 | 238.8 | 7.2 | 2228.2 | 2555.9 | 9450.9 |
| in it, `apply` that defines a root | 11 | 8852.5 | 8912.9 | 9643.3 | 9643.3 | 9643.3 |
| in it, `publish` | 11 | 14733.4 | 14680.1 | 15631.4 | 15631.4 | 15631.4 |

Slowest transactions, in milliseconds, and the second they ended at: 25.3 at 34.7, 25.2 at 14.9, 24.9 at 24.8, 24.8 at 84.5, 24.5 at 5.1, 23.9 at 44.6, 23.9 at 54.6, 23.8 at 64.5, 23.5 at 94.7, 23.2 at 104.7.

| | fill | steady |
|---|---|---|
| seconds | 578.2 | 113.8 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 46302 MiB | 9114 MiB |
| written, as Linux sent to the disk | 46953 MiB | 9201 MiB |
| read from the disk | 32013 MiB | 9514 MiB |
| CPU seconds, all threads | 402.8 | 78.4 |
| slowest transaction, milliseconds | 134.3 | 25.3 |

| steady | |
|---|---|
| records a second, elapsed | 3515 |
| records a second, in the engine | 3527 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 26.45 |
| files at the end | 2867, 1644 MiB |
| memory at most | 793 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 704.2 s |
| of that, counted by Linux as waiting for a disk | 64.2 s |
| CPU time, all threads | 489.3 s |
| `nvme2n1`: read, written | 43220, 69091 MiB |
| speed, both ways | 167 MB/s |
| requests | 3035 a second, 54 KiB each |
| busy | 23% of the time |
| queue depth while busy | 1.4 |
