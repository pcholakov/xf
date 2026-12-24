133 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 54.3 MiB for 32.0 MiB received in the cycle
11 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 55.3 MiB for 32.0 MiB received in the cycle
group /mnt/nvme/xf-compare/tenants/store retained=200000 timeline=results-tenants/nvme/typical-60.csv tenants=60 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 300.5 | 58.4 | 1507.3 | 2293.8 | 979878.4 |
| begin | 200000 | 0.1 | 0.1 | 0.2 | 0.4 | 30.7 |
| `get` that finds a value | 573967 | 10.4 | 2.0 | 159.7 | 352.3 | 749.1 |
| `get` that finds none | 82025 | 40.8 | 20.5 | 278.5 | 417.8 | 767.4 |
| scan of a prefix | 127988 | 76.6 | 32.3 | 450.6 | 753.7 | 1548.7 |
| buffer the writes of a record | 400000 | 1.4 | 1.1 | 5.5 | 15.1 | 52.2 |
| commit | 200000 | 202.0 | 37.9 | 1179.6 | 1900.5 | 979822.0 |
| in it, `apply` in one store | 767976 | 38.8 | 3.9 | 852.0 | 1212.4 | 2269.9 |
| in it, `apply` that ends a cycle, all stores | 11 | 797576.9 | 805306.4 | 843773.1 | 843773.1 | 843773.1 |
| in it, `publish`, all stores | 11 | 129916.6 | 130023.4 | 139776.6 | 139776.6 | 139776.6 |

Slowest transactions, in milliseconds, and the second they ended at: 979.9 at 51.1, 979.6 at 35.4, 966.2 at 25.0, 961.2 at 45.9, 940.0 at 14.6, 931.2 at 40.6, 922.9 at 19.6, 919.9 at 30.2, 884.5 at 56.3, 880.4 at 9.6.

| | fill | steady |
|---|---|---|
| seconds | 351.7 | 60.5 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 21673 MiB | 2339 MiB |
| written, as Linux sent to the disk | 23006 MiB | 2481 MiB |
| read from the disk | 2811 MiB | 2634 MiB |
| CPU seconds, all threads | 128.4 | 24.2 |
| slowest transaction, milliseconds | 1391.3 | 979.9 |

| steady | |
|---|---|
| records a second, elapsed | 6615 |
| records a second, in the engine | 6656 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.13 |
| files at the end | 8178, 1730 MiB |
| memory at most | 298 MiB |
| calls of merge operators | 2890009 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 419.9 s |
| of that, counted by Linux as waiting for a disk | 59.8 s |
| CPU time, all threads | 158.3 s |
| `nvme2n1`: read, written | 6751, 38828 MiB |
| speed, both ways | 114 MB/s |
| requests | 4212 a second, 26 KiB each |
| busy | 28% of the time |
| queue depth while busy | 1.3 |
