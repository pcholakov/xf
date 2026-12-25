xf /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=cache/xf-24g.csv helper=1 stagger=140000 batch=2 records=1000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 12000000 | 420.2 | 33.8 | 270.3 | 11010.0 | 28311.6 | 55574.5 | 121702.6 |
| begin | 12000000 | 0.9 | 0.5 | 0.8 | 1.6 | 16.9 | 966.7 | 9582.5 |
| `get` that finds a value | 34455675 | 21.9 | 1.7 | 19.5 | 42.0 | 5505.0 | 16777.2 | 35440.3 |
| `get` that finds none | 4904391 | 8.1 | 2.6 | 3.8 | 26.1 | 802.8 | 11534.3 | 26986.8 |
| scan of a prefix | 7680032 | 411.0 | 22.5 | 104.4 | 11272.2 | 22020.1 | 32505.9 | 57193.6 |
| buffer the writes of a record | 24000000 | 1.5 | 0.7 | 3.3 | 7.6 | 18.9 | 30.2 | 6534.7 |
| commit | 12000000 | 87.0 | 23.0 | 53.2 | 507.9 | 16515.1 | 54526.0 | 121695.9 |
| in it, `apply` of a record | 23999292 | 42.8 | 8.4 | 28.7 | 81.9 | 6553.6 | 47185.9 | 121687.4 |
| in it, `apply` that ends a cycle | 708 | 319.7 | 286.7 | 352.3 | 1572.9 | 2737.1 | 2737.1 | 2737.1 |
| transaction of 128, while filling | 875213 | 18554.6 | 2883.6 | 75497.5 | 134217.7 | 176160.8 | 264241.2 | 561683.8 |

Slowest transactions, in milliseconds, and the second they ended at: 73.9 at 107.7, 73.2 at 48.1, 67.4 at 141.9, 64.8 at 174.2, 64.3 at 2.6, 63.5 at 2.4, 63.2 at 58.3, 62.2 at 40.6, 61.4 at 78.5, 60.8 at 56.3.

| | fill | steady |
|---|---|---|
| seconds | 686.6 | 257.7 |
| received, keys and values | 96758 MiB | 20876 MiB |
| written, as the program asked | 328234 MiB | 88407 MiB |
| written, as Linux sent to the disk | 328859 MiB | 88576 MiB |
| read from the disk | 7816 MiB | 24579 MiB |
| CPU seconds, all threads | 4212.6 | 1694.7 |
| slowest transaction, milliseconds | 561.7 | 121.7 |

| steady | |
|---|---|
| records a second, elapsed | 93117 |
| records a second, in the engine | 114229 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.24 |
| files at the end | 6626, 26490 MiB |
| memory at most | 6148 MiB |
| calls of merge operators | 80880251 |
| read | 59415751 found, 4904391 missing, digest 06c871a706b1792c |
| contents | 195882681 pairs, digest 964f7e81cbab748e |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 1056.0 s |
| of that, counted by Linux as waiting for a disk | 615.2 s |
| CPU time, all threads | 5982.4 s |
| `nvme1n1`: read, written | 40234, 425463 MiB |
| speed, both ways | 462 MB/s |
| requests | 3387 a second, 133 KiB each |
| busy | 93% of the time |
| queue depth while busy | 27.0 |
