133 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 749.8 MiB for 32.0 MiB received in the cycle
11 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 1406.3 MiB for 32.0 MiB received in the cycle
group /mnt/nvme/xf-compare/tenants/store retained=200000 timeline=results-tenants/nvme/typical-60-preset-burst.csv tenants=60 burst=80 scaled=0 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 388.0 | 34.8 | 1212.4 | 2064.4 | 5174292.3 |
| begin | 200000 | 0.1 | 0.1 | 0.2 | 0.2 | 28.8 |
| `get` that finds a value | 575365 | 12.7 | 1.6 | 270.3 | 393.2 | 839.2 |
| `get` that finds none | 80660 | 23.9 | 12.8 | 286.7 | 401.4 | 565.4 |
| scan of a prefix | 128048 | 62.4 | 26.6 | 393.2 | 688.1 | 914.5 |
| buffer the writes of a record | 400000 | 1.3 | 1.0 | 6.0 | 14.3 | 67.5 |
| commit | 200000 | 299.1 | 21.0 | 262.1 | 1736.7 | 5174234.2 |
| in it, `apply` in one store | 767986 | 8.7 | 2.9 | 65.5 | 401.4 | 4330.3 |
| in it, `apply` that ends a cycle, all stores | 11 | 4708606.3 | 4697620.5 | 5072834.3 | 5072834.3 | 5072834.3 |
| in it, `publish`, all stores | 11 | 89844.8 | 88080.4 | 107923.2 | 107923.2 | 107923.2 |

Slowest transactions, in milliseconds, and the second they ended at: 5174.3 at 6.9, 5075.8 at 14.0, 5064.1 at 21.1, 4784.7 at 41.5, 4722.3 at 48.3, 4708.4 at 55.2, 4707.6 at 27.9, 4692.6 at 34.6, 4660.6 at 68.9, 4635.7 at 62.1.

| | fill | steady |
|---|---|---|
| seconds | 414.7 | 77.9 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 99737 MiB | 16222 MiB |
| written, as Linux sent to the disk | 99995 MiB | 16257 MiB |
| read from the disk | 75846 MiB | 15650 MiB |
| CPU seconds, all threads | 260.4 | 46.3 |
| slowest transaction, milliseconds | 5068.1 | 5174.3 |

| steady | |
|---|---|
| records a second, elapsed | 5132 |
| records a second, in the engine | 5154 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 46.72 |
| files at the end | 508, 1567 MiB |
| memory at most | 250 MiB |
| calls of merge operators | 2888585 |
| read | 991507 found, 80660 missing, digest acd6c524f45c55c5 |
| contents | 8147578 pairs, digest 2ceb15477ecbc1fb |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 498.8 s |
| of that, counted by Linux as waiting for a disk | 85.5 s |
| CPU time, all threads | 311.7 s |
| `nvme2n1`: read, written | 92674, 119528 MiB |
| speed, both ways | 446 MB/s |
| requests | 5797 a second, 75 KiB each |
| busy | 42% of the time |
| queue depth while busy | 2.6 |
