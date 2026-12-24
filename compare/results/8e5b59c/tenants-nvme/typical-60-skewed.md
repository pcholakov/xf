133 cycles; 61 stores, of which 60.7 had writes in each; the `apply` that ends one wrote 50.5 MiB for 32.0 MiB received in the cycle
11 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 60.1 MiB for 32.0 MiB received in the cycle
group /mnt/nvme/xf-compare/tenants/store retained=200000 timeline=results-tenants/nvme/typical-60-skewed.csv tenants=60 skew=80 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 187.1 | 48.1 | 1245.2 | 1998.8 | 892866.2 |
| begin | 200000 | 0.1 | 0.1 | 0.2 | 0.3 | 29.6 |
| `get` that finds a value | 573967 | 7.5 | 1.7 | 139.3 | 360.4 | 829.0 |
| `get` that finds none | 82025 | 26.4 | 18.4 | 196.6 | 409.6 | 758.7 |
| scan of a prefix | 127988 | 78.4 | 32.8 | 516.1 | 819.2 | 1405.6 |
| buffer the writes of a record | 400000 | 1.4 | 1.0 | 5.8 | 15.4 | 76.8 |
| commit | 200000 | 101.6 | 29.7 | 950.3 | 1736.7 | 892754.7 |
| in it, `apply` in one store | 767976 | 15.3 | 3.3 | 127.0 | 1310.7 | 2594.3 |
| in it, `apply` that ends a cycle, all stores | 11 | 651236.1 | 637534.2 | 796947.6 | 796947.6 | 796947.6 |
| in it, `publish`, all stores | 11 | 91621.3 | 90177.5 | 119512.4 | 119512.4 | 119512.4 |

Slowest transactions, in milliseconds, and the second they ended at: 892.9 at 16.1, 888.8 at 28.9, 863.8 at 25.6, 860.7 at 12.8, 843.9 at 19.3, 722.0 at 22.4, 708.6 at 32.1, 702.1 at 9.2, 600.1 at 5.9, 587.1 at 2.8.

| | fill | steady |
|---|---|---|
| seconds | 206.3 | 37.8 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 24317 MiB | 2542 MiB |
| written, as Linux sent to the disk | 24805 MiB | 2593 MiB |
| read from the disk | 2226 MiB | 2162 MiB |
| CPU seconds, all threads | 118.1 | 21.4 |
| slowest transaction, milliseconds | 867.5 | 892.9 |

| steady | |
|---|---|
| records a second, elapsed | 10591 |
| records a second, in the engine | 10691 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.45 |
| files at the end | 2048, 1785 MiB |
| memory at most | 283 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 250.4 s |
| of that, counted by Linux as waiting for a disk | 29.8 s |
| CPU time, all threads | 144.6 s |
| `nvme2n1`: read, written | 5577, 33028 MiB |
| speed, both ways | 162 MB/s |
| requests | 3506 a second, 45 KiB each |
| busy | 22% of the time |
| queue depth while busy | 1.8 |
