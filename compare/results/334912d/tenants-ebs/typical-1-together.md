together /mnt/ebs/xf-together/store retained=200000 timeline=results-ebs/typical-1-together.csv tenants=1 table_kib=2048 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 340.9 | 45.1 | 6684.7 | 8388.6 | 28694.7 |
| begin | 200000 | 0.0 | 0.0 | 0.1 | 0.1 | 26.1 |
| `get` that finds a value | 573967 | 15.8 | 1.7 | 737.3 | 1015.8 | 3555.8 |
| `get` that finds none | 82025 | 4.4 | 2.7 | 22.5 | 786.4 | 1410.1 |
| scan of a prefix | 127988 | 165.0 | 20.0 | 1736.7 | 2424.8 | 5315.4 |
| buffer the writes of a record | 400000 | 1.9 | 1.2 | 7.6 | 20.5 | 292.5 |
| commit | 200000 | 184.3 | 27.1 | 6684.7 | 7602.2 | 28686.0 |
| in it, `apply` of a record | 399989 | 90.7 | 11.8 | 950.3 | 7077.9 | 12344.6 |
| in it, `apply` that defines a root | 11 | 6353.7 | 6160.4 | 8652.5 | 8652.5 | 8652.5 |
| in it, `publish` | 11 | 19096.2 | 19398.7 | 19953.4 | 19953.4 | 19953.4 |

Slowest transactions, in milliseconds, and the second they ended at: 28.7 at 5.6, 26.2 at 21.6, 26.1 at 57.1, 26.0 at 32.5, 25.5 at 11.1, 25.5 at 62.9, 25.3 at 16.3, 24.9 at 26.9, 24.9 at 50.9, 24.7 at 44.6.

| | fill | steady |
|---|---|---|
| seconds | 336.7 | 68.6 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13176 MiB | 1398 MiB |
| written, as Linux sent to the disk | 13275 MiB | 1408 MiB |
| read from the disk | 403 MiB | 624 MiB |
| CPU seconds, all threads | 141.3 | 24.5 |
| slowest transaction, milliseconds | 117.8 | 28.7 |

| steady | |
|---|---|
| records a second, elapsed | 5831 |
| records a second, in the engine | 5866 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.05 |
| files at the end | 1042, 1057 MiB |
| memory at most | 362 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 414.0 s |
| of that, counted by Linux as waiting for a disk | 127.8 s |
| CPU time, all threads | 170.4 s |
| `nvme1n1`: read, written | 1516, 15681 MiB |
| speed, both ways | 44 MB/s |
| requests | 547 a second, 78 KiB each |
| busy | 53% of the time |
| queue depth while busy | 1.6 |
