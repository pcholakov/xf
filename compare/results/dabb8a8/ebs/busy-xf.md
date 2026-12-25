xf /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/busy-xf.csv records=400000 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 3286.3 | 2064.4 | 14155.8 | 50331.6 | 292295.7 |
| begin | 50000 | 2.4 | 2.3 | 5.1 | 17.4 | 233.1 |
| `get` that finds a value | 573967 | 34.7 | 2.8 | 933.9 | 1212.4 | 3677.7 |
| `get` that finds none | 82025 | 177.2 | 120.8 | 1048.6 | 1376.3 | 4376.4 |
| scan of a prefix | 127988 | 732.5 | 507.9 | 2359.3 | 3276.8 | 12579.4 |
| buffer the writes of a record | 400000 | 1.8 | 0.9 | 7.7 | 15.9 | 111.7 |
| commit | 50000 | 706.2 | 327.7 | 2162.7 | 48234.5 | 292112.8 |
| in it, `apply` of a record | 399989 | 80.6 | 33.8 | 933.9 | 1835.0 | 77488.6 |
| in it, `apply` that ends a cycle | 11 | 236803.8 | 234881.0 | 268957.9 | 268957.9 | 268957.9 |
| in it, `publish` | 11 | 22998.0 | 23068.7 | 24382.9 | 24382.9 | 24382.9 |

Slowest transactions, in milliseconds, and the second they ended at: 292.3 at 107.5, 288.2 at 121.3, 283.5 at 51.3, 271.7 at 11.1, 266.5 at 134.6, 260.5 at 24.6, 253.1 at 37.5, 245.0 at 93.4, 244.4 at 149.5, 242.8 at 79.5.

| | fill | steady |
|---|---|---|
| seconds | 400.3 | 164.7 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23487 MiB | 2365 MiB |
| written, as Linux sent to the disk | 23494 MiB | 2366 MiB |
| read from the disk | 3176 MiB | 2444 MiB |
| CPU seconds, all threads | 354.1 | 101.5 |
| slowest transaction, milliseconds | 282.1 | 292.3 |

| steady | |
|---|---|
| records a second, elapsed | 2429 |
| records a second, in the engine | 2434 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.80 |
| files at the end | 1755 MiB |
| memory at most | 396 MiB |
| calls of merge operators | 4950478 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 579.4 s |
| of that, counted by Linux as waiting for a disk | 86.9 s |
| CPU time, all threads | 463.2 s |
| `nvme1n1`: read, written | 6681, 26021 MiB |
| speed, both ways | 59 MB/s |
| requests | 479 a second, 121 KiB each |
| busy | 21% of the time |
| queue depth while busy | 3.8 |
