133 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 64.7 MiB for 32.0 MiB received in the cycle
11 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 58.9 MiB for 32.0 MiB received in the cycle
group /mnt/nvme/xf-compare/tenants/store retained=200000 timeline=results-tenants/nvme/typical-60-2mib.csv tenants=60 table_kib=2048 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 156.7 | 46.1 | 1179.6 | 1835.0 | 439127.0 |
| begin | 200000 | 0.1 | 0.1 | 0.2 | 0.3 | 22.0 |
| `get` that finds a value | 573967 | 7.6 | 2.0 | 135.2 | 376.8 | 765.8 |
| `get` that finds none | 82025 | 26.9 | 17.4 | 294.9 | 417.8 | 554.4 |
| scan of a prefix | 127988 | 71.6 | 30.7 | 499.7 | 819.2 | 1311.9 |
| buffer the writes of a record | 400000 | 1.4 | 1.1 | 6.0 | 14.6 | 104.0 |
| commit | 200000 | 75.0 | 29.2 | 950.3 | 1507.3 | 438318.0 |
| in it, `apply` in one store | 767976 | 14.5 | 3.5 | 155.6 | 1212.4 | 2326.9 |
| in it, `apply` that ends a cycle, all stores | 11 | 233454.4 | 243269.6 | 311034.9 | 311034.9 | 311034.9 |
| in it, `publish`, all stores | 11 | 83229.1 | 71303.2 | 126865.8 | 126865.8 | 126865.8 |

Slowest transactions, in milliseconds, and the second they ended at: 439.1 at 10.7, 384.6 at 26.6, 355.5 at 2.6, 334.4 at 13.6, 333.7 at 5.2, 327.3 at 7.9, 314.3 at 21.1, 313.4 at 29.3, 263.4 at 18.6, 233.3 at 23.9.

| | fill | steady |
|---|---|---|
| seconds | 146.5 | 31.7 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 17863 MiB | 2196 MiB |
| written, as Linux sent to the disk | 18049 MiB | 2215 MiB |
| read from the disk | 4219 MiB | 2089 MiB |
| CPU seconds, all threads | 102.1 | 19.8 |
| slowest transaction, milliseconds | 1045.4 | 439.1 |

| steady | |
|---|---|
| records a second, elapsed | 12620 |
| records a second, in the engine | 12766 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 6.37 |
| files at the end | 1356, 1697 MiB |
| memory at most | 299 MiB |
| calls of merge operators | 2889605 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 184.8 s |
| of that, counted by Linux as waiting for a disk | 21.4 s |
| CPU time, all threads | 127.4 s |
| `nvme2n1`: read, written | 7459, 23191 MiB |
| speed, both ways | 174 MB/s |
| requests | 3162 a second, 54 KiB each |
| busy | 20% of the time |
| queue depth while busy | 1.7 |
