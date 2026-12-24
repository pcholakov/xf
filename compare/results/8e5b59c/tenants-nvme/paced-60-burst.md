133 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 54.3 MiB for 32.0 MiB received in the cycle
30 cycles; 61 stores, of which 57.7 had writes in each; the `apply` that ends one wrote 78.7 MiB for 3.3 MiB received in the cycle
group /mnt/nvme/xf-compare/tenants/store retained=200000 timeline=results-tenants/nvme/paced-60-burst.csv tenants=60 burst=80 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 62591 | 706.7 | 28.2 | 3932.2 | 7733.2 | 2478718.0 |
| begin | 62591 | 0.3 | 0.3 | 0.4 | 0.7 | 1.9 |
| `get` that finds a value | 143710 | 14.6 | 2.6 | 200.7 | 401.4 | 907.5 |
| `get` that finds none | 20298 | 29.4 | 18.4 | 204.8 | 376.8 | 432.9 |
| scan of a prefix | 31996 | 82.7 | 36.9 | 516.1 | 819.2 | 1140.6 |
| buffer the writes of a record | 100000 | 2.5 | 2.6 | 7.3 | 13.6 | 171.8 |
| commit | 62591 | 617.1 | 14.1 | 2359.3 | 6160.4 | 2478638.7 |
| in it, `apply` in one store | 191945 | 25.2 | 4.5 | 737.3 | 1179.6 | 2366.8 |
| in it, `apply` that ends a cycle, all stores | 30 | 1004420.4 | 956301.3 | 2336051.1 | 2336051.1 | 2336051.1 |
| in it, `publish`, all stores | 30 | 115702.3 | 115343.4 | 143944.0 | 143944.0 | 143944.0 |
| record, from arrival to commit | 100000 | 238629.3 | 139.3 | 1845493.8 | 2415919.1 | 2479618.5 |

Slowest transactions, in milliseconds, and the second they ended at: 2478.7 at 6.3, 2055.6 at 9.2, 1339.2 at 11.6, 1150.7 at 60.3, 1130.9 at 66.6, 1122.8 at 92.3, 1120.1 at 18.0, 1116.7 at 56.9, 1097.0 at 89.3, 1088.7 at 37.5.

| | fill | steady |
|---|---|---|
| seconds | 356.4 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 21673 MiB | 2666 MiB |
| written, as Linux sent to the disk | 23006 MiB | 2832 MiB |
| read from the disk | 2991 MiB | 595 MiB |
| CPU seconds, all threads | 132.2 | 14.3 |
| slowest transaction, milliseconds | 1376.5 | 2478.7 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 2261 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 32.56 |
| files at the end | 7311, 1552 MiB |
| memory at most | 226 MiB |
| calls of merge operators | 2672536 |
| read | 247690 found, 20298 missing, digest b2add3bbbb3b1585 |
| contents | 8148070 pairs, digest 2cb6ffb79e449cd8 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 463.9 s |
| of that, counted by Linux as waiting for a disk | 59.0 s |
| CPU time, all threads | 152.2 s |
| `nvme2n1`: read, written | 4780, 39503 MiB |
| speed, both ways | 100 MB/s |
| requests | 3705 a second, 26 KiB each |
| busy | 24% of the time |
| queue depth while busy | 1.3 |
