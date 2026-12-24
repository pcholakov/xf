133 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 64.7 MiB for 32.0 MiB received in the cycle
3 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 57.9 MiB for 32.0 MiB received in the cycle
group /mnt/nvme/xf-compare/tenants/store retained=200000 timeline=results-tenants/nvme/paced-60-2mib.csv tenants=60 table_kib=2048 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 98827 | 102.1 | 23.0 | 1278.0 | 1966.1 | 389145.7 |
| begin | 98827 | 0.1 | 0.1 | 0.2 | 0.3 | 17.4 |
| `get` that finds a value | 143465 | 10.1 | 2.6 | 196.6 | 409.6 | 778.7 |
| `get` that finds none | 20536 | 29.4 | 21.5 | 352.3 | 434.2 | 524.1 |
| scan of a prefix | 32020 | 100.3 | 33.8 | 737.3 | 999.4 | 1191.1 |
| buffer the writes of a record | 100000 | 1.8 | 1.3 | 7.7 | 12.3 | 109.4 |
| commit | 98827 | 46.9 | 14.6 | 753.7 | 1605.6 | 389093.0 |
| in it, `apply` in one store | 191996 | 18.2 | 4.4 | 196.6 | 1441.8 | 2376.5 |
| in it, `apply` that ends a cycle, all stores | 3 | 241328.5 | 264241.2 | 269563.9 | 269563.9 | 269563.9 |
| in it, `publish`, all stores | 3 | 99601.6 | 113246.2 | 123942.8 | 123942.8 | 123942.8 |
| record, from arrival to commit | 100000 | 2196.3 | 79.9 | 42991.6 | 352321.5 | 392303.3 |

Slowest transactions, in milliseconds, and the second they ended at: 389.1 at 96.0, 383.5 at 62.1, 256.8 at 28.1, 5.0 at 28.1, 4.1 at 96.0, 4.0 at 96.0, 3.8 at 62.1, 3.7 at 28.1, 3.7 at 96.0, 3.5 at 96.0.

| | fill | steady |
|---|---|---|
| seconds | 151.5 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 17863 MiB | 578 MiB |
| written, as Linux sent to the disk | 18049 MiB | 583 MiB |
| read from the disk | 4250 MiB | 535 MiB |
| CPU seconds, all threads | 101.5 | 6.6 |
| slowest transaction, milliseconds | 1123.6 | 389.1 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 9912 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 6.70 |
| files at the end | 1213, 1505 MiB |
| memory at most | 271 MiB |
| calls of merge operators | 2672546 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 257.9 s |
| of that, counted by Linux as waiting for a disk | 17.8 s |
| CPU time, all threads | 113.3 s |
| `nvme2n1`: read, written | 5896, 21344 MiB |
| speed, both ways | 111 MB/s |
| requests | 1906 a second, 57 KiB each |
| busy | 13% of the time |
| queue depth while busy | 1.6 |
