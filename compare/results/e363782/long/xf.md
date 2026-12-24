xf /mnt/nvme/xf-compare/store retained=200000 batch=2 records=3000000 timeline=results-after/profile/xf.csv

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 1500000 | 184.9 | 46.1 | 1278.0 | 11010.0 | 75241.0 |
| begin | 1500000 | 0.8 | 0.7 | 2.2 | 8.7 | 191.7 |
| `get` that finds a value | 4310558 | 12.6 | 1.9 | 163.8 | 417.8 | 1029.5 |
| `get` that finds none | 609461 | 42.9 | 16.9 | 385.0 | 655.4 | 1141.8 |
| scan of a prefix | 960032 | 97.7 | 31.7 | 737.3 | 1114.1 | 1731.9 |
| buffer the writes of a record | 3000000 | 1.4 | 0.7 | 6.1 | 14.8 | 321.0 |
| commit | 1500000 | 65.2 | 20.5 | 393.2 | 11010.0 | 75232.1 |
| in it, `apply` of a record | 2999912 | 30.1 | 8.2 | 221.2 | 1278.0 | 32979.8 |
| in it, `apply` that ends a cycle | 88 | 57460.0 | 57671.7 | 64479.8 | 64479.8 | 64479.8 |
| in it, `publish` | 88 | 10169.9 | 9961.5 | 13773.8 | 13773.8 | 13773.8 |

Slowest transactions, in milliseconds, and the second they ended at: 75.2 at 147.6, 72.3 at 175.1, 72.3 at 171.5, 72.2 at 45.2, 71.9 at 248.3, 71.3 at 161.1, 70.9 at 122.0, 70.7 at 157.3, 70.6 at 131.5, 70.2 at 154.0.

| | fill | steady |
|---|---|---|
| seconds | 126.0 | 280.0 |
| received, keys and values | 3973 MiB | 2609 MiB |
| written, as the program asked | 23587 MiB | 17554 MiB |
| written, as Linux sent to the disk | 23594 MiB | 17559 MiB |
| read from the disk | 2822 MiB | 23156 MiB |
| CPU seconds, all threads | 117.4 | 183.0 |
| slowest transaction, milliseconds | 69.3 | 75.2 |

| steady | |
|---|---|
| records a second, elapsed | 10713 |
| records a second, in the engine | 10815 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.73 |
| files at the end | 2295 MiB |
| memory at most | 302 MiB |
| calls of merge operators | 6852053 |
| read | 7430662 found, 609461 missing, digest 785670afd26bd87d |
| contents | 8175639 pairs, digest dd086ebb1fb4c7fd |
