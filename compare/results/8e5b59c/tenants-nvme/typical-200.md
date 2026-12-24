133 cycles; 201 stores, of which 200.9 had writes in each; the `apply` that ends one wrote 138.8 MiB for 32.0 MiB received in the cycle
11 cycles; 201 stores, of which 201.0 had writes in each; the `apply` that ends one wrote 178.8 MiB for 32.0 MiB received in the cycle
group /mnt/nvme/xf-compare/tenants/store retained=200000 timeline=results-tenants/nvme/typical-200.csv tenants=200 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 315.1 | 45.1 | 1212.4 | 1900.5 | 2948765.7 |
| begin | 200000 | 0.3 | 0.3 | 0.5 | 0.8 | 29.8 |
| `get` that finds a value | 573967 | 10.6 | 2.1 | 159.7 | 360.4 | 713.0 |
| `get` that finds none | 82025 | 44.4 | 20.0 | 319.5 | 426.0 | 567.1 |
| scan of a prefix | 127988 | 62.9 | 30.2 | 368.6 | 671.7 | 902.3 |
| buffer the writes of a record | 400000 | 1.6 | 1.3 | 6.0 | 15.9 | 212.0 |
| commit | 200000 | 222.7 | 28.2 | 983.0 | 1474.6 | 2947974.1 |
| in it, `apply` in one store | 767976 | 20.7 | 3.5 | 704.5 | 1081.3 | 2386.6 |
| in it, `apply` that ends a cycle, all stores | 11 | 2236119.1 | 2348810.2 | 2587913.9 | 2587913.9 | 2587913.9 |
| in it, `publish`, all stores | 11 | 325934.0 | 343932.9 | 379965.3 | 379965.3 | 379965.3 |

Slowest transactions, in milliseconds, and the second they ended at: 2948.8 at 33.1, 2940.8 at 10.7, 2911.5 at 27.1, 2819.6 at 39.0, 2686.6 at 16.6, 2686.3 at 44.6, 2636.4 at 55.5, 2336.7 at 49.9, 2163.5 at 60.7, 2124.8 at 4.9.

| | fill | steady |
|---|---|---|
| seconds | 469.5 | 63.4 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 27818 MiB | 2868 MiB |
| written, as Linux sent to the disk | 29610 MiB | 3049 MiB |
| read from the disk | 3710 MiB | 2569 MiB |
| CPU seconds, all threads | 154.3 | 24.9 |
| slowest transaction, milliseconds | 2822.1 | 2948.8 |

| steady | |
|---|---|
| records a second, elapsed | 6311 |
| records a second, in the engine | 6348 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 8.76 |
| files at the end | 8269, 1642 MiB |
| memory at most | 394 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 541.7 s |
| of that, counted by Linux as waiting for a disk | 84.2 s |
| CPU time, all threads | 185.9 s |
| `nvme2n1`: read, written | 7610, 52302 MiB |
| speed, both ways | 116 MB/s |
| requests | 4355 a second, 26 KiB each |
| busy | 29% of the time |
| queue depth while busy | 1.3 |
