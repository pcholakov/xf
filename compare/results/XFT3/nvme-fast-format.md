xf /mnt/nvme/xf-pauses-e/store retained=200000 helper=1 batch=32 timeline=results/nvme-fast-format.csv records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12500 | 1361.4 | 983.0 | 3342.3 | 10747.9 | 394260.9 |
| begin | 12500 | 1.7 | 1.0 | 2.0 | 294.9 | 532.9 |
| `get` that finds a value | 573967 | 5.0 | 1.3 | 54.3 | 352.3 | 2704.8 |
| `get` that finds none | 82025 | 2.5 | 1.9 | 17.9 | 43.0 | 531.6 |
| scan of a prefix | 127988 | 48.7 | 14.3 | 450.6 | 802.8 | 4127.8 |
| buffer the writes of a record | 400000 | 1.5 | 0.8 | 7.0 | 15.9 | 39.3 |
| commit | 12500 | 565.7 | 278.5 | 753.7 | 9961.5 | 394114.6 |
| in it, `apply` of a record | 399989 | 17.2 | 5.6 | 36.9 | 196.6 | 393760.8 |
| in it, `apply` that ends a cycle | 11 | 222.9 | 188.4 | 567.9 | 567.9 | 567.9 |
| in it, `publish` | 11 | 3031.0 | 3080.2 | 3799.3 | 3799.3 | 3799.3 |

Slowest transactions, in milliseconds, and the second they ended at: 394.3 at 5.5, 358.2 at 11.2, 325.0 at 15.4, 305.3 at 8.3, 298.4 at 2.4, 272.4 at 9.7, 254.3 at 3.9, 249.8 at 16.8, 234.5 at 0.7, 215.6 at 13.9.

| | fill | steady |
|---|---|---|
| seconds | 108.7 | 17.3 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13776 MiB | 1553 MiB |
| written, as Linux sent to the disk | 13802 MiB | 1556 MiB |
| read from the disk | 321 MiB | 511 MiB |
| CPU seconds, all threads | 134.2 | 21.2 |
| slowest transaction, milliseconds | 1065.0 | 394.3 |

| steady | |
|---|---|
| records a second, elapsed | 23158 |
| records a second, in the engine | 23505 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.47 |
| files at the end | 261, 1051 MiB |
| memory at most | 276 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 130.0 s |
| of that, counted by Linux as waiting for a disk | 4.3 s |
| CPU time, all threads | 159.2 s |
| `nvme2n1`: read, written | 1199, 15639 MiB |
| speed, both ways | 136 MB/s |
| requests | 1510 a second, 88 KiB each |
| busy | 7% of the time |
| queue depth while busy | 4.5 |
