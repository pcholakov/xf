xf /mnt/nvme/xf-compare/v3/store retained=200000 timeline=results/nvme/long-hard-xf.csv helper=1 records=8000000 batch=2 random=100

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4000000 | 114.3 | 27.1 | 1179.6 | 1933.3 | 6590.3 |
| begin | 4000000 | 0.8 | 0.6 | 1.7 | 15.1 | 2827.8 |
| `get` that finds a value | 11506971 | 9.0 | 1.4 | 180.2 | 426.0 | 3907.0 |
| `get` that finds none | 1613036 | 3.9 | 2.0 | 23.6 | 352.3 | 3039.6 |
| scan of a prefix | 2560008 | 93.5 | 18.4 | 802.8 | 1212.4 | 5834.1 |
| buffer the writes of a record | 8000000 | 1.2 | 0.6 | 6.0 | 14.6 | 321.3 |
| commit | 4000000 | 23.8 | 18.4 | 84.0 | 819.2 | 6373.5 |
| in it, `apply` of a record | 7999764 | 11.3 | 6.5 | 45.1 | 385.0 | 6365.9 |
| in it, `apply` that ends a cycle | 236 | 300.0 | 217.1 | 671.7 | 824.0 | 824.0 |

Slowest transactions, in milliseconds, and the second they ended at: 6.6 at 102.8, 6.4 at 381.4, 6.4 at 185.9, 6.0 at 151.9, 6.0 at 190.6, 5.9 at 101.0, 5.8 at 456.5, 5.8 at 356.3, 5.8 at 239.6, 5.8 at 10.1.

| | fill | steady |
|---|---|---|
| seconds | 97.1 | 464.9 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 22559 MiB | 48411 MiB |
| written, as Linux sent to the disk | 22603 MiB | 48505 MiB |
| read from the disk | 2758 MiB | 55654 MiB |
| CPU seconds, all threads | 121.8 | 442.2 |
| slowest transaction, milliseconds | 21.8 | 6.6 |

| steady | |
|---|---|
| records a second, elapsed | 17207 |
| records a second, in the engine | 17494 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 6.97 |
| files at the end | 280, 1946 MiB |
| memory at most | 306 MiB |
| calls of merge operators | 8360678 |
| read | 19826997 found, 1613036 missing, digest cc5fb5db24664927 |
| contents | 8186514 pairs, digest 77fb7136f8f488f6 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 568.2 s |
| of that, counted by Linux as waiting for a disk | 81.2 s |
| CPU time, all threads | 568.8 s |
| `nvme2n1`: read, written | 59747, 72364 MiB |
| speed, both ways | 244 MB/s |
| requests | 4693 a second, 51 KiB each |
| busy | 41% of the time |
| queue depth while busy | 2.1 |
