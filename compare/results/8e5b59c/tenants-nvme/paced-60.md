133 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 54.3 MiB for 32.0 MiB received in the cycle
3 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 53.5 MiB for 32.0 MiB received in the cycle
group /mnt/nvme/xf-compare/tenants/store retained=200000 timeline=results-tenants/nvme/paced-60.csv tenants=60 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 96981 | 190.7 | 27.6 | 1474.6 | 2490.4 | 935949.7 |
| begin | 96981 | 0.1 | 0.1 | 0.2 | 0.3 | 19.2 |
| `get` that finds a value | 143465 | 13.8 | 2.6 | 270.3 | 434.2 | 870.4 |
| `get` that finds none | 20536 | 50.3 | 24.6 | 360.4 | 475.1 | 788.1 |
| scan of a prefix | 32020 | 112.6 | 37.9 | 753.7 | 1032.2 | 1428.7 |
| buffer the writes of a record | 100000 | 2.0 | 1.4 | 7.6 | 14.1 | 61.6 |
| commit | 96981 | 120.2 | 18.9 | 1179.6 | 1540.1 | 935897.9 |
| in it, `apply` in one store | 191996 | 46.8 | 5.2 | 1081.3 | 1376.3 | 2585.4 |
| in it, `apply` that ends a cycle, all stores | 3 | 729031.2 | 771751.9 | 798945.5 | 798945.5 | 798945.5 |
| in it, `publish`, all stores | 3 | 122041.0 | 127926.3 | 134466.2 | 134466.2 | 134466.2 |
| record, from arrival to commit | 100000 | 12591.3 | 86.0 | 570425.3 | 889192.4 | 938481.8 |

Slowest transactions, in milliseconds, and the second they ended at: 935.9 at 96.5, 891.4 at 28.7, 733.5 at 62.4, 5.3 at 28.8, 5.2 at 62.5, 5.2 at 96.6, 5.2 at 28.7, 4.8 at 96.6, 4.8 at 96.6, 4.6 at 96.6.

| | fill | steady |
|---|---|---|
| seconds | 340.4 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 21673 MiB | 591 MiB |
| written, as Linux sent to the disk | 23006 MiB | 627 MiB |
| read from the disk | 3001 MiB | 718 MiB |
| CPU seconds, all threads | 132.4 | 8.9 |
| slowest transaction, milliseconds | 1313.1 | 935.9 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 5407 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.20 |
| files at the end | 7187, 1529 MiB |
| memory at most | 294 MiB |
| calls of merge operators | 2672546 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 448.1 s |
| of that, counted by Linux as waiting for a disk | 56.4 s |
| CPU time, all threads | 147.0 s |
| `nvme2n1`: read, written | 4979, 35996 MiB |
| speed, both ways | 96 MB/s |
| requests | 3586 a second, 26 KiB each |
| busy | 21% of the time |
| queue depth while busy | 1.4 |
