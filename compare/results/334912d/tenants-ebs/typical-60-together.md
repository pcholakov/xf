together /mnt/ebs/xf-together/store retained=200000 timeline=results-ebs/typical-60-together.csv tenants=60 table_kib=2048 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 301.0 | 38.9 | 6553.6 | 8388.6 | 22939.9 |
| begin | 200000 | 0.1 | 0.1 | 0.3 | 0.4 | 35.3 |
| `get` that finds a value | 573967 | 12.7 | 1.9 | 622.6 | 983.0 | 2277.4 |
| `get` that finds none | 82025 | 3.9 | 2.5 | 24.1 | 57.3 | 1585.0 |
| scan of a prefix | 127988 | 123.7 | 17.9 | 1441.8 | 2064.4 | 6141.5 |
| buffer the writes of a record | 400000 | 2.0 | 1.5 | 8.7 | 21.0 | 112.6 |
| commit | 200000 | 179.5 | 22.0 | 6553.6 | 7995.4 | 22936.1 |
| in it, `apply` of a record | 399989 | 88.1 | 9.7 | 1212.4 | 7209.0 | 14659.7 |
| in it, `apply` that defines a root | 11 | 1273.4 | 1179.6 | 2208.9 | 2208.9 | 2208.9 |
| in it, `publish` | 11 | 18633.7 | 18874.4 | 20718.7 | 20718.7 | 20718.7 |

Slowest transactions, in milliseconds, and the second they ended at: 22.9 at 40.3, 21.5 at 54.1, 20.3 at 26.6, 19.8 at 46.9, 19.8 at 32.4, 19.8 at 19.3, 19.7 at 15.8, 19.7 at 11.9, 19.5 at 8.1, 19.4 at 22.8.

| | fill | steady |
|---|---|---|
| seconds | 325.5 | 60.6 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10832 MiB | 1200 MiB |
| written, as Linux sent to the disk | 10921 MiB | 1210 MiB |
| read from the disk | 1177 MiB | 639 MiB |
| CPU seconds, all threads | 129.9 | 22.1 |
| slowest transaction, milliseconds | 95.0 | 22.9 |

| steady | |
|---|---|
| records a second, elapsed | 6603 |
| records a second, in the engine | 6645 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 3.48 |
| files at the end | 1142, 1065 MiB |
| memory at most | 325 MiB |
| calls of merge operators | 2888764 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 395.2 s |
| of that, counted by Linux as waiting for a disk | 120.9 s |
| CPU time, all threads | 157.5 s |
| `nvme1n1`: read, written | 2299, 13312 MiB |
| speed, both ways | 41 MB/s |
| requests | 545 a second, 74 KiB each |
| busy | 55% of the time |
| queue depth while busy | 1.4 |
