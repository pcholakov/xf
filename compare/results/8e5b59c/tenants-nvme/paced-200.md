133 cycles; 201 stores, of which 200.9 had writes in each; the `apply` that ends one wrote 138.8 MiB for 32.0 MiB received in the cycle
3 cycles; 201 stores, of which 201.0 had writes in each; the `apply` that ends one wrote 187.6 MiB for 32.0 MiB received in the cycle
group /mnt/nvme/xf-compare/tenants/store retained=200000 timeline=results-tenants/nvme/paced-200.csv tenants=200 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 91223 | 229.2 | 37.9 | 1343.5 | 2949.1 | 2995473.7 |
| begin | 91223 | 0.6 | 0.6 | 0.8 | 1.0 | 16.5 |
| `get` that finds a value | 143465 | 17.8 | 9.0 | 294.9 | 393.2 | 642.6 |
| `get` that finds none | 20536 | 64.3 | 28.7 | 376.8 | 442.4 | 677.6 |
| scan of a prefix | 32020 | 80.4 | 32.3 | 442.4 | 770.0 | 984.4 |
| buffer the writes of a record | 100000 | 3.6 | 3.2 | 8.1 | 12.3 | 216.0 |
| commit | 91223 | 154.0 | 20.5 | 1114.1 | 1409.0 | 2995255.6 |
| in it, `apply` in one store | 191996 | 29.0 | 6.8 | 852.0 | 1310.7 | 2238.7 |
| in it, `apply` that ends a cycle, all stores | 3 | 2417426.3 | 2599086.4 | 2599086.4 | 2599086.4 | 2599086.4 |
| in it, `publish`, all stores | 3 | 343549.4 | 343932.9 | 388429.7 | 388429.7 | 388429.7 |
| record, from arrival to commit | 100000 | 126723.1 | 108.5 | 2550136.8 | 2952790.0 | 2997725.5 |

Slowest transactions, in milliseconds, and the second they ended at: 2995.5 at 98.6, 2915.7 at 64.6, 2395.6 at 30.2, 5.8 at 64.7, 5.5 at 64.9, 5.3 at 64.9, 5.3 at 98.7, 5.2 at 30.4, 4.9 at 98.6, 4.7 at 64.7.

| | fill | steady |
|---|---|---|
| seconds | 455.1 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 27818 MiB | 792 MiB |
| written, as Linux sent to the disk | 29610 MiB | 842 MiB |
| read from the disk | 4047 MiB | 777 MiB |
| CPU seconds, all threads | 154.4 | 10.9 |
| slowest transaction, milliseconds | 2931.9 | 2995.5 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 4782 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 9.68 |
| files at the end | 7919, 1573 MiB |
| memory at most | 355 MiB |
| calls of merge operators | 2672546 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 563.5 s |
| of that, counted by Linux as waiting for a disk | 75.9 s |
| CPU time, all threads | 171.6 s |
| `nvme2n1`: read, written | 6152, 48783 MiB |
| speed, both ways | 102 MB/s |
| requests | 3781 a second, 26 KiB each |
| busy | 24% of the time |
| queue depth while busy | 1.3 |
