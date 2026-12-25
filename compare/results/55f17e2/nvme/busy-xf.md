xf /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/busy-xf.csv helper=1 records=400000 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 334.1 | 200.7 | 1769.5 | 3407.9 | 6059.0 |
| begin | 50000 | 1.3 | 0.6 | 1.9 | 192.5 | 2594.1 |
| `get` that finds a value | 573967 | 5.4 | 1.3 | 94.2 | 352.3 | 2625.7 |
| `get` that finds none | 82025 | 2.7 | 2.0 | 18.9 | 102.4 | 563.3 |
| scan of a prefix | 127988 | 51.5 | 16.1 | 458.8 | 819.2 | 3857.1 |
| buffer the writes of a record | 400000 | 1.3 | 0.7 | 6.1 | 15.1 | 499.6 |
| commit | 50000 | 124.2 | 71.7 | 1146.9 | 2949.1 | 4524.5 |
| in it, `apply` of a record | 399989 | 15.1 | 6.1 | 57.3 | 1146.9 | 4424.5 |
| in it, `apply` that ends a cycle | 11 | 185.1 | 176.1 | 230.7 | 230.7 | 230.7 |

Slowest transactions, in milliseconds, and the second they ended at: 6.1 at 0.1, 5.3 at 7.0, 5.1 at 6.2, 5.1 at 14.0, 4.6 at 4.3, 4.5 at 2.9, 4.5 at 1.9, 4.4 at 0.1, 4.3 at 9.2, 4.3 at 7.6.

| | fill | steady |
|---|---|---|
| seconds | 107.4 | 17.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13414 MiB | 1487 MiB |
| written, as Linux sent to the disk | 13440 MiB | 1490 MiB |
| read from the disk | 418 MiB | 546 MiB |
| CPU seconds, all threads | 138.9 | 21.3 |
| slowest transaction, milliseconds | 19.4 | 6.1 |

| steady | |
|---|---|
| records a second, elapsed | 23504 |
| records a second, in the engine | 23948 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.28 |
| files at the end | 264, 1062 MiB |
| memory at most | 277 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 128.7 s |
| of that, counted by Linux as waiting for a disk | 3.8 s |
| CPU time, all threads | 164.0 s |
| `nvme2n1`: read, written | 1343, 15204 MiB |
| speed, both ways | 135 MB/s |
| requests | 1528 a second, 86 KiB each |
| busy | 7% of the time |
| queue depth while busy | 4.3 |
