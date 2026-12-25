xf /mnt/nvme/xf-compare/tenants/store retained=200000 timeline=results-tenants/nvme/typical-xf.csv batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 141.3 | 38.9 | 1245.2 | 2359.3 | 7046.5 |
| begin | 200000 | 0.6 | 0.5 | 1.4 | 2.4 | 33.1 |
| `get` that finds a value | 573967 | 5.8 | 1.4 | 112.6 | 294.9 | 771.0 |
| `get` that finds none | 82025 | 19.5 | 16.1 | 147.5 | 352.3 | 610.0 |
| scan of a prefix | 127988 | 89.7 | 32.3 | 589.8 | 868.4 | 1302.9 |
| buffer the writes of a record | 400000 | 1.1 | 0.5 | 5.4 | 12.3 | 68.6 |
| commit | 200000 | 56.6 | 22.0 | 499.7 | 2162.7 | 7040.3 |
| in it, `apply` of a record | 399989 | 27.7 | 10.2 | 249.9 | 1900.5 | 4024.0 |
| in it, `apply` that ends a cycle | 11 | 1059.6 | 852.0 | 3804.6 | 3804.6 | 3804.6 |
| in it, `publish` | 11 | 2577.3 | 2687.0 | 3416.1 | 3416.1 | 3416.1 |

Slowest transactions, in milliseconds, and the second they ended at: 7.0 at 2.2, 5.1 at 16.8, 4.2 at 11.7, 4.1 at 19.1, 4.1 at 21.3, 4.0 at 11.7, 4.0 at 2.6, 3.9 at 26.2, 3.9 at 4.6, 3.8 at 14.6.

| | fill | steady |
|---|---|---|
| seconds | 113.8 | 28.6 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23354 MiB | 2515 MiB |
| written, as Linux sent to the disk | 23399 MiB | 2520 MiB |
| read from the disk | 2239 MiB | 2289 MiB |
| CPU seconds, all threads | 98.6 | 18.8 |
| slowest transaction, milliseconds | 27.6 | 7.0 |

| steady | |
|---|---|
| records a second, elapsed | 13994 |
| records a second, in the engine | 14156 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.24 |
| files at the end | 261, 1789 MiB |
| memory at most | 258 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 147.3 s |
| of that, counted by Linux as waiting for a disk | 12.9 s |
| CPU time, all threads | 121.3 s |
| `nvme2n1`: read, written | 5643, 26308 MiB |
| speed, both ways | 228 MB/s |
| requests | 2769 a second, 80 KiB each |
| busy | 16% of the time |
| queue depth while busy | 3.9 |
