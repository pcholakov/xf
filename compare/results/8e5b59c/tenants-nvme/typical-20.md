133 cycles; 21 stores, of which 21.0 had writes in each; the `apply` that ends one wrote 49.6 MiB for 32.0 MiB received in the cycle
11 cycles; 21 stores, of which 21.0 had writes in each; the `apply` that ends one wrote 48.7 MiB for 32.0 MiB received in the cycle
group /mnt/nvme/xf-compare/tenants/store retained=200000 timeline=results-tenants/nvme/typical-20.csv tenants=20 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 246.2 | 56.3 | 1409.0 | 2162.7 | 625187.1 |
| begin | 200000 | 0.1 | 0.1 | 0.1 | 0.2 | 22.1 |
| `get` that finds a value | 573967 | 9.8 | 1.9 | 155.6 | 360.4 | 814.2 |
| `get` that finds none | 82025 | 36.6 | 20.0 | 286.7 | 409.6 | 702.9 |
| scan of a prefix | 127988 | 78.2 | 32.3 | 483.3 | 802.8 | 1245.0 |
| buffer the writes of a record | 400000 | 1.3 | 1.0 | 5.5 | 14.3 | 105.1 |
| commit | 200000 | 150.4 | 37.9 | 1114.1 | 1736.7 | 624677.6 |
| in it, `apply` in one store | 767976 | 31.2 | 4.0 | 819.2 | 1179.6 | 2604.4 |
| in it, `apply` that ends a cycle, all stores | 11 | 475039.1 | 494927.9 | 573039.9 | 573039.9 | 573039.9 |
| in it, `publish`, all stores | 11 | 44624.1 | 45088.8 | 50644.6 | 50644.6 | 50644.6 |

Slowest transactions, in milliseconds, and the second they ended at: 625.2 at 16.8, 592.2 at 8.1, 577.3 at 21.2, 568.7 at 12.5, 564.7 at 33.9, 542.0 at 25.5, 514.6 at 3.8, 493.6 at 29.6, 443.1 at 42.2, 422.1 at 38.1.

| | fill | steady |
|---|---|---|
| seconds | 269.3 | 49.6 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 21778 MiB | 2351 MiB |
| written, as Linux sent to the disk | 22683 MiB | 2448 MiB |
| read from the disk | 2423 MiB | 2349 MiB |
| CPU seconds, all threads | 117.4 | 23.1 |
| slowest transaction, milliseconds | 995.7 | 625.2 |

| steady | |
|---|---|
| records a second, elapsed | 8062 |
| records a second, in the engine | 8124 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.04 |
| files at the end | 5961, 1738 MiB |
| memory at most | 261 MiB |
| calls of merge operators | 2888769 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 325.6 s |
| of that, counted by Linux as waiting for a disk | 44.6 s |
| CPU time, all threads | 145.7 s |
| `nvme2n1`: read, written | 6023, 33969 MiB |
| speed, both ways | 129 MB/s |
| requests | 3862 a second, 33 KiB each |
| busy | 26% of the time |
| queue depth while busy | 1.4 |
