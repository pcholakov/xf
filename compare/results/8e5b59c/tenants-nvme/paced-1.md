133 cycles; 1 stores, of which 1.0 had writes in each; the `apply` that ends one wrote 13.0 MiB for 32.0 MiB received in the cycle
3 cycles; 1 stores, of which 1.0 had writes in each; the `apply` that ends one wrote 13.0 MiB for 32.0 MiB received in the cycle
group /mnt/nvme/xf-compare/tenants/store retained=200000 timeline=results-tenants/nvme/paced-1.csv tenants=1 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 99639 | 101.8 | 36.9 | 901.1 | 2162.7 | 50798.8 |
| begin | 99639 | 0.1 | 0.1 | 0.2 | 0.8 | 1.2 |
| `get` that finds a value | 143465 | 13.7 | 10.0 | 155.6 | 376.8 | 820.5 |
| `get` that finds none | 20536 | 29.4 | 23.0 | 79.9 | 294.9 | 544.9 |
| scan of a prefix | 32020 | 98.2 | 39.9 | 557.1 | 802.8 | 1102.2 |
| buffer the writes of a record | 100000 | 2.7 | 1.9 | 6.5 | 9.5 | 304.8 |
| commit | 99639 | 41.7 | 21.0 | 262.1 | 2031.6 | 50784.9 |
| in it, `apply` in one store | 99997 | 38.9 | 20.0 | 278.5 | 1998.8 | 3777.3 |
| in it, `apply` that ends a cycle, all stores | 3 | 44277.7 | 45088.8 | 46772.3 | 46772.3 | 46772.3 |
| in it, `publish`, all stores | 3 | 2603.3 | 2162.7 | 3939.5 | 3939.5 | 3939.5 |
| record, from arrival to commit | 100000 | 253.9 | 139.3 | 1179.6 | 27787.3 | 61655.1 |

Slowest transactions, in milliseconds, and the second they ended at: 50.8 at 61.8, 46.4 at 27.9, 43.7 at 95.6, 13.5 at 27.9, 11.9 at 95.6, 11.7 at 61.8, 3.8 at 65.3, 3.8 at 66.8, 3.7 at 32.3, 3.7 at 72.2.

| | fill | steady |
|---|---|---|
| seconds | 116.5 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 23378 MiB | 653 MiB |
| written, as Linux sent to the disk | 23423 MiB | 655 MiB |
| read from the disk | 2225 MiB | 565 MiB |
| CPU seconds, all threads | 101.1 | 9.0 |
| slowest transaction, milliseconds | 53.5 | 50.8 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 9857 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.53 |
| files at the end | 233, 1602 MiB |
| memory at most | 244 MiB |
| calls of merge operators | 2672546 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 221.8 s |
| of that, counted by Linux as waiting for a disk | 10.1 s |
| CPU time, all threads | 114.4 s |
| `nvme2n1`: read, written | 3876, 24440 MiB |
| speed, both ways | 134 MB/s |
| requests | 1428 a second, 92 KiB each |
| busy | 6% of the time |
| queue depth while busy | 5.4 |
