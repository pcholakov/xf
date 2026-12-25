xf /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-4000-stagger-xf.csv stagger=140000 helper=1 batch=32 rate=4000 records=800000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 18858208 | 49.5 | 21.0 | 450.6 | 753.7 | 12881.9 |
| begin | 18858208 | 1.8 | 1.2 | 8.4 | 167.9 | 2739.2 |
| `get` that finds a value | 27561383 | 6.4 | 2.4 | 45.1 | 159.7 | 3170.0 |
| `get` that finds none | 3926750 | 4.5 | 3.6 | 30.2 | 127.0 | 2384.5 |
| scan of a prefix | 6144256 | 51.4 | 21.5 | 327.7 | 573.4 | 3031.7 |
| buffer the writes of a record | 19200000 | 1.9 | 1.2 | 8.7 | 15.6 | 1143.1 |
| commit | 18858208 | 18.7 | 13.3 | 71.7 | 147.5 | 6669.7 |
| in it, `apply` of a record | 19199435 | 17.5 | 12.3 | 69.6 | 229.4 | 5944.9 |
| in it, `apply` that ends a cycle | 565 | 325.2 | 319.5 | 507.9 | 547.4 | 547.4 |
| record, from arrival to commit | 19200000 | 119.7 | 79.9 | 589.8 | 2031.6 | 23538.2 |

Slowest transactions, in milliseconds, and the second they ended at: 12.9 at 0.1, 12.0 at 0.1, 6.8 at 75.3, 6.6 at 0.1, 6.5 at 0.1, 6.2 at 0.0, 5.0 at 41.4, 4.9 at 143.0, 4.8 at 75.2, 4.6 at 58.3.

| | fill | steady |
|---|---|---|
| seconds | 302.6 | 200.0 |
| received, keys and values | 96758 MiB | 16701 MiB |
| written, as the program asked | 328213 MiB | 70679 MiB |
| written, as Linux sent to the disk | 328838 MiB | 70814 MiB |
| read from the disk | 7885 MiB | 21596 MiB |
| CPU seconds, all threads | 4777.1 | 1578.7 |
| slowest transaction, milliseconds | 92.3 | 12.9 |

| steady | |
|---|---|
| records a second, elapsed | 95995 |
| records a second, in the engine | 493656 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.24 |
| files at the end | 6634, 26356 MiB |
| memory at most | 6138 MiB |
| calls of merge operators | 77441765 |
| read | 47530187 found, 3926750 missing, digest 946e12a682958981 |
| contents | 195828181 pairs, digest 021735e4bc384d4f |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 568.3 s |
| of that, counted by Linux as waiting for a disk | 15.9 s |
| CPU time, all threads | 6417.6 s |
| `nvme2n1`: read, written | 39074, 408878 MiB |
| speed, both ways | 827 MB/s |
| requests | 9197 a second, 88 KiB each |
| busy | 33% of the time |
| queue depth while busy | 6.3 |
