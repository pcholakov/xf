xf /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/busy-xf.csv helper=1 records=400000 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 661.0 | 200.7 | 4849.7 | 10223.6 | 21232.5 |
| begin | 50000 | 1.3 | 0.7 | 2.0 | 192.5 | 837.3 |
| `get` that finds a value | 573967 | 11.9 | 1.4 | 524.3 | 966.7 | 2737.5 |
| `get` that finds none | 82025 | 3.5 | 2.2 | 21.5 | 360.4 | 1705.1 |
| scan of a prefix | 127988 | 137.1 | 20.0 | 1703.9 | 2424.8 | 4578.1 |
| buffer the writes of a record | 400000 | 1.5 | 0.7 | 7.0 | 18.9 | 255.1 |
| commit | 50000 | 154.5 | 77.8 | 1671.2 | 9699.3 | 14957.0 |
| in it, `apply` of a record | 399989 | 18.8 | 6.5 | 50.2 | 1933.3 | 14873.1 |
| in it, `apply` that ends a cycle | 11 | 198.3 | 192.5 | 270.8 | 270.8 | 270.8 |

Slowest transactions, in milliseconds, and the second they ended at: 21.2 at 0.3, 18.1 at 0.7, 15.5 at 0.2, 15.0 at 31.0, 13.5 at 29.2, 13.2 at 0.9, 13.1 at 0.6, 12.9 at 0.4, 11.9 at 1.4, 11.8 at 18.8.

| | fill | steady |
|---|---|---|
| seconds | 162.1 | 33.4 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13414 MiB | 1487 MiB |
| written, as Linux sent to the disk | 13440 MiB | 1490 MiB |
| read from the disk | 418 MiB | 551 MiB |
| CPU seconds, all threads | 144.7 | 23.2 |
| slowest transaction, milliseconds | 37.3 | 21.2 |

| steady | |
|---|---|
| records a second, elapsed | 11973 |
| records a second, in the engine | 12102 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.28 |
| files at the end | 264, 1062 MiB |
| memory at most | 276 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 202.5 s |
| of that, counted by Linux as waiting for a disk | 31.5 s |
| CPU time, all threads | 172.0 s |
| `nvme1n1`: read, written | 1347, 15208 MiB |
| speed, both ways | 86 MB/s |
| requests | 680 a second, 123 KiB each |
| busy | 40% of the time |
| queue depth while busy | 3.2 |
