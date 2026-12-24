together /mnt/nvme/xf-together/store retained=200000 timeline=results/typical-200-together.csv tenants=200 table_kib=2048 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 185.7 | 61.4 | 1507.3 | 2293.8 | 9328.1 |
| begin | 200000 | 0.4 | 0.3 | 0.7 | 1.3 | 30.3 |
| `get` that finds a value | 573967 | 6.7 | 1.9 | 120.8 | 335.9 | 524.0 |
| `get` that finds none | 82025 | 2.9 | 2.1 | 22.5 | 116.7 | 397.4 |
| scan of a prefix | 127988 | 49.5 | 12.5 | 376.8 | 655.4 | 1121.9 |
| buffer the writes of a record | 400000 | 1.9 | 1.5 | 7.2 | 15.9 | 117.5 |
| commit | 200000 | 129.3 | 25.1 | 1441.8 | 2031.6 | 9323.7 |
| in it, `apply` of a record | 399989 | 63.1 | 10.8 | 1081.3 | 1638.4 | 3364.6 |
| in it, `apply` that defines a root | 11 | 2232.4 | 2228.2 | 2426.0 | 2426.0 | 2426.0 |
| in it, `publish` | 11 | 6221.1 | 6160.4 | 7010.9 | 7010.9 | 7010.9 |

Slowest transactions, in milliseconds, and the second they ended at: 9.3 at 34.3, 9.3 at 20.1, 9.2 at 23.7, 8.8 at 16.8, 8.7 at 13.6, 8.5 at 27.0, 8.4 at 1.9, 8.4 at 10.4, 8.3 at 30.6, 8.1 at 4.6.

| | fill | steady |
|---|---|---|
| seconds | 212.7 | 37.5 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 16453 MiB | 2208 MiB |
| written, as Linux sent to the disk | 16623 MiB | 2228 MiB |
| read from the disk | 621 MiB | 1004 MiB |
| CPU seconds, all threads | 166.1 | 27.5 |
| slowest transaction, milliseconds | 37.2 | 9.3 |

| steady | |
|---|---|
| records a second, elapsed | 10671 |
| records a second, in the engine | 10771 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 6.40 |
| files at the end | 1445, 1116 MiB |
| memory at most | 402 MiB |
| calls of merge operators | 2892927 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 256.6 s |
| of that, counted by Linux as waiting for a disk | 17.6 s |
| CPU time, all threads | 199.5 s |
| `nvme2n1`: read, written | 2174, 21965 MiB |
| speed, both ways | 99 MB/s |
| requests | 1773 a second, 54 KiB each |
| busy | 11% of the time |
| queue depth while busy | 1.7 |
