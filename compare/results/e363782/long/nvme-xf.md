xf /mnt/nvme/xf-compare/store retained=200000 timeline=results-long/nvme/long-xf.csv records=8000000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4000000 | 212.4 | 46.1 | 1474.6 | 11272.2 | 72159.7 |
| begin | 4000000 | 0.8 | 0.7 | 2.4 | 7.8 | 125.0 |
| `get` that finds a value | 11506971 | 15.3 | 1.9 | 241.7 | 475.1 | 1186.7 |
| `get` that finds none | 1613036 | 57.7 | 18.4 | 434.2 | 737.3 | 1191.7 |
| scan of a prefix | 2560008 | 113.5 | 36.9 | 802.8 | 1146.9 | 1852.1 |
| buffer the writes of a record | 8000000 | 1.4 | 0.7 | 6.1 | 14.1 | 756.3 |
| commit | 4000000 | 68.9 | 20.5 | 426.0 | 11010.0 | 72152.9 |
| in it, `apply` of a record | 7999764 | 32.0 | 8.4 | 245.8 | 1605.6 | 31813.6 |
| in it, `apply` that ends a cycle | 236 | 57159.6 | 57671.7 | 60817.4 | 61781.8 | 61781.8 |
| in it, `publish` | 236 | 9231.5 | 9175.0 | 11796.5 | 12217.6 | 12217.6 |

Slowest transactions, in milliseconds, and the second they ended at: 72.2 at 114.7, 72.0 at 121.4, 70.6 at 270.0, 70.2 at 700.8, 70.1 at 326.8, 70.0 at 765.3, 69.8 at 255.1, 69.8 at 483.9, 69.7 at 131.0, 69.7 at 146.7.

| | fill | steady |
|---|---|---|
| seconds | 125.8 | 857.0 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 23587 MiB | 49072 MiB |
| written, as Linux sent to the disk | 23594 MiB | 49088 MiB |
| read from the disk | 2831 MiB | 79407 MiB |
| CPU seconds, all threads | 117.3 | 523.6 |
| slowest transaction, milliseconds | 71.0 | 72.2 |

| steady | |
|---|---|
| records a second, elapsed | 9335 |
| records a second, in the engine | 9415 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.05 |
| files at the end | 2609 MiB |
| memory at most | 311 MiB |
| calls of merge operators | 10684792 |
| read | 19826997 found, 1613036 missing, digest 8cf16ab7b9052145 |
| contents | 8186514 pairs, digest 07a36107ce42a532 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 990.4 s |
| of that, counted by Linux as waiting for a disk | 201.1 s |
| CPU time, all threads | 646.8 s |
| `nvme2n1`: read, written | 84168, 73155 MiB |
| speed, both ways | 167 MB/s |
| requests | 4020 a second, 40 KiB each |
| busy | 35% of the time |
| queue depth while busy | 2.3 |
