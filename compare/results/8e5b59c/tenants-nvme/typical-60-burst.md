133 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 54.3 MiB for 32.0 MiB received in the cycle
124 cycles; 61 stores, of which 57.4 had writes in each; the `apply` that ends one wrote 71.0 MiB for 3.1 MiB received in the cycle
group /mnt/nvme/xf-compare/tenants/store retained=200000 timeline=results-tenants/nvme/typical-60-burst.csv tenants=60 burst=80 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 768.5 | 44.0 | 1081.3 | 1736.7 | 1992144.5 |
| begin | 200000 | 0.1 | 0.1 | 0.2 | 0.5 | 23.1 |
| `get` that finds a value | 575365 | 9.2 | 1.5 | 151.6 | 208.9 | 763.1 |
| `get` that finds none | 80660 | 22.2 | 16.4 | 155.6 | 213.0 | 351.4 |
| scan of a prefix | 128048 | 66.4 | 33.8 | 335.9 | 450.6 | 1033.2 |
| buffer the writes of a record | 400000 | 1.3 | 1.0 | 5.0 | 15.9 | 67.4 |
| commit | 200000 | 687.9 | 22.0 | 901.1 | 1540.1 | 1992097.7 |
| in it, `apply` in one store | 767760 | 24.0 | 2.7 | 737.3 | 950.3 | 1928.5 |
| in it, `apply` that ends a cycle, all stores | 124 | 852269.1 | 889192.4 | 1342177.3 | 1878798.0 | 1878798.0 |
| in it, `publish`, all stores | 124 | 103447.7 | 111149.1 | 129939.0 | 129939.0 | 129939.0 |

Slowest transactions, in milliseconds, and the second they ended at: 1992.1 at 2.5, 1407.5 at 4.2, 1167.4 at 133.0, 1133.3 at 76.5, 1130.1 at 108.1, 1124.9 at 100.7, 1119.8 at 60.6, 1108.9 at 150.1, 1099.1 at 75.1, 1097.0 at 137.0.

| | fill | steady |
|---|---|---|
| seconds | 339.2 | 154.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 21673 MiB | 10206 MiB |
| written, as Linux sent to the disk | 23006 MiB | 10842 MiB |
| read from the disk | 2733 MiB | 1764 MiB |
| CPU seconds, all threads | 132.0 | 47.1 |
| slowest transaction, milliseconds | 1200.4 | 1992.1 |

| steady | |
|---|---|
| records a second, elapsed | 2597 |
| records a second, in the engine | 2603 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 31.16 |
| files at the end | 7882, 1652 MiB |
| memory at most | 226 MiB |
| calls of merge operators | 2888585 |
| read | 991507 found, 80660 missing, digest acd6c524f45c55c5 |
| contents | 8147578 pairs, digest 2ceb15477ecbc1fb |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 501.1 s |
| of that, counted by Linux as waiting for a disk | 74.1 s |
| CPU time, all threads | 184.9 s |
| `nvme2n1`: read, written | 5752, 52456 MiB |
| speed, both ways | 122 MB/s |
| requests | 4421 a second, 27 KiB each |
| busy | 27% of the time |
| queue depth while busy | 1.3 |
