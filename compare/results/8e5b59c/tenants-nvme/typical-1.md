133 cycles; 1 stores, of which 1.0 had writes in each; the `apply` that ends one wrote 13.0 MiB for 32.0 MiB received in the cycle
11 cycles; 1 stores, of which 1.0 had writes in each; the `apply` that ends one wrote 13.0 MiB for 32.0 MiB received in the cycle
group /mnt/nvme/xf-compare/tenants/store retained=200000 timeline=results-tenants/nvme/typical-1.csv tenants=1 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 139.1 | 35.8 | 1212.4 | 2359.3 | 47170.4 |
| begin | 200000 | 0.0 | 0.0 | 0.1 | 0.1 | 27.8 |
| `get` that finds a value | 573967 | 5.8 | 1.5 | 108.5 | 286.7 | 723.4 |
| `get` that finds none | 82025 | 19.2 | 16.1 | 143.4 | 360.4 | 613.4 |
| scan of a prefix | 127988 | 88.6 | 31.7 | 589.8 | 901.1 | 1282.4 |
| buffer the writes of a record | 400000 | 1.2 | 0.6 | 5.6 | 13.8 | 340.4 |
| commit | 200000 | 55.4 | 20.5 | 458.8 | 2162.7 | 47167.3 |
| in it, `apply` in one store | 399989 | 26.0 | 9.2 | 237.6 | 1900.5 | 3978.0 |
| in it, `apply` that ends a cycle, all stores | 11 | 41431.0 | 41943.0 | 43580.4 | 43580.4 | 43580.4 |
| in it, `publish`, all stores | 11 | 2746.7 | 2883.6 | 3576.5 | 3576.5 | 3576.5 |

Slowest transactions, in milliseconds, and the second they ended at: 47.2 at 4.3, 46.5 at 18.7, 46.2 at 20.9, 46.1 at 23.2, 45.3 at 11.3, 45.2 at 1.9, 44.8 at 25.7, 44.4 at 13.8, 43.0 at 9.2, 42.6 at 16.5.

| | fill | steady |
|---|---|---|
| seconds | 111.9 | 28.1 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23378 MiB | 2491 MiB |
| written, as Linux sent to the disk | 23423 MiB | 2496 MiB |
| read from the disk | 2228 MiB | 2215 MiB |
| CPU seconds, all threads | 97.0 | 18.5 |
| slowest transaction, milliseconds | 52.1 | 47.2 |

| steady | |
|---|---|
| records a second, elapsed | 14212 |
| records a second, in the engine | 14382 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.17 |
| files at the end | 261, 1789 MiB |
| memory at most | 254 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 145.1 s |
| of that, counted by Linux as waiting for a disk | 12.4 s |
| CPU time, all threads | 119.6 s |
| `nvme2n1`: read, written | 5559, 26308 MiB |
| speed, both ways | 230 MB/s |
| requests | 2785 a second, 81 KiB each |
| busy | 16% of the time |
| queue depth while busy | 3.8 |
