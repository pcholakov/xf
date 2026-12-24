xf /mnt/nvme/xf-compare/store retained=200000 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 524.2 | 159.7 | 3080.2 | 19922.9 | 256347.0 |
| begin | 200000 | 1.0 | 0.8 | 2.6 | 10.5 | 192.3 |
| `get` that finds a value | 573967 | 23.0 | 2.6 | 225.3 | 450.6 | 900.6 |
| `get` that finds none | 82025 | 135.5 | 116.7 | 335.9 | 458.8 | 759.7 |
| scan of a prefix | 127988 | 408.6 | 409.6 | 835.6 | 1081.3 | 21278.3 |
| buffer the writes of a record | 400000 | 1.4 | 0.7 | 6.1 | 14.8 | 149.2 |
| commit | 200000 | 137.4 | 71.7 | 393.2 | 19398.7 | 256331.3 |
| in it, `apply` of a record | 399989 | 62.1 | 31.7 | 262.1 | 819.2 | 63138.0 |
| in it, `apply` that ends a cycle | 11 | 209665.9 | 209715.2 | 246938.2 | 246938.2 | 246938.2 |
| in it, `publish` | 11 | 10266.9 | 10223.6 | 11969.7 | 11969.7 | 11969.7 |

Slowest transactions, in milliseconds, and the second they ended at: 256.3 at 69.6, 254.9 at 78.4, 241.4 at 32.8, 221.4 at 7.1, 220.9 at 87.1, 217.5 at 15.8, 205.8 at 60.2, 205.5 at 51.4, 202.1 at 96.0, 201.1 at 41.7.

| | fill | steady |
|---|---|---|
| seconds | 351.1 | 105.2 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23487 MiB | 2365 MiB |
| written, as Linux sent to the disk | 23494 MiB | 2366 MiB |
| read from the disk | 3178 MiB | 2470 MiB |
| CPU seconds, all threads | 342.2 | 95.6 |
| slowest transaction, milliseconds | 235.6 | 256.3 |

| steady | |
|---|---|
| records a second, elapsed | 3801 |
| records a second, in the engine | 3815 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.80 |
| files at the end | 1755 MiB |
| memory at most | 398 MiB |
| calls of merge operators | 4880933 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |
