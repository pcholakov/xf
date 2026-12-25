133 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 749.8 MiB for 32.0 MiB received in the cycle
11 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 1466.5 MiB for 32.0 MiB received in the cycle
group /mnt/nvme/xf-compare/tenants/store retained=200000 timeline=results-tenants/nvme/typical-60-preset.csv tenants=60 scaled=0 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 410.0 | 28.2 | 1179.6 | 1900.5 | 5166884.6 |
| begin | 200000 | 0.1 | 0.1 | 0.2 | 0.2 | 69.2 |
| `get` that finds a value | 573967 | 13.8 | 1.8 | 278.5 | 401.4 | 748.6 |
| `get` that finds none | 82025 | 56.7 | 15.4 | 376.8 | 450.6 | 786.3 |
| scan of a prefix | 127988 | 66.7 | 27.1 | 409.6 | 720.9 | 928.4 |
| buffer the writes of a record | 400000 | 1.3 | 1.0 | 6.3 | 14.1 | 88.2 |
| commit | 200000 | 301.7 | 17.9 | 84.0 | 409.6 | 5166591.2 |
| in it, `apply` in one store | 767976 | 5.2 | 2.8 | 27.6 | 143.4 | 3660.9 |
| in it, `apply` that ends a cycle, all stores | 11 | 4980853.1 | 5046422.7 | 5046422.7 | 5046422.7 | 5046422.7 |
| in it, `publish`, all stores | 11 | 110456.6 | 111149.1 | 117457.6 | 117457.6 | 117457.6 |

Slowest transactions, in milliseconds, and the second they ended at: 5166.9 at 36.0, 5155.2 at 21.5, 5152.5 at 50.8, 5145.2 at 65.6, 5138.8 at 58.1, 5104.0 at 43.4, 5103.5 at 72.9, 5075.0 at 80.2, 5029.3 at 6.8, 5007.5 at 14.1.

| | fill | steady |
|---|---|---|
| seconds | 414.9 | 82.3 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 99737 MiB | 16132 MiB |
| written, as Linux sent to the disk | 99995 MiB | 16166 MiB |
| read from the disk | 75830 MiB | 15988 MiB |
| CPU seconds, all threads | 259.3 | 46.9 |
| slowest transaction, milliseconds | 5090.7 | 5166.9 |

| steady | |
|---|---|
| records a second, elapsed | 4858 |
| records a second, in the engine | 4879 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 46.47 |
| files at the end | 485, 1468 MiB |
| memory at most | 250 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 503.4 s |
| of that, counted by Linux as waiting for a disk | 90.4 s |
| CPU time, all threads | 311.2 s |
| `nvme2n1`: read, written | 92949, 119494 MiB |
| speed, both ways | 442 MB/s |
| requests | 5806 a second, 74 KiB each |
| busy | 42% of the time |
| queue depth while busy | 2.6 |
