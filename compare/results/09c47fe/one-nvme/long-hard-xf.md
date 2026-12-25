xf /mnt/nvme/xf-v4/store partitions=1 retained=200000 timeline=final/nvme/long-hard-xf.csv helper=1 random=100 batch=2 records=8000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4000000 | 127.5 | 27.6 | 475.1 | 1310.7 | 2031.6 | 2949.1 | 6132.6 |
| begin | 4000000 | 0.6 | 0.4 | 0.6 | 1.9 | 17.4 | 393.2 | 1211.0 |
| `get` that finds a value | 11506971 | 9.9 | 1.4 | 17.9 | 286.7 | 458.8 | 688.1 | 1967.4 |
| `get` that finds none | 1613036 | 4.4 | 2.3 | 3.5 | 26.1 | 385.0 | 524.3 | 1184.9 |
| scan of a prefix | 2560008 | 109.2 | 22.0 | 376.8 | 884.7 | 1310.7 | 1736.7 | 3217.7 |
| buffer the writes of a record | 8000000 | 1.4 | 0.7 | 2.9 | 6.9 | 16.9 | 26.1 | 483.9 |
| commit | 4000000 | 24.1 | 18.9 | 43.0 | 92.2 | 573.4 | 1900.5 | 6103.2 |
| in it, `apply` of a record | 7999764 | 11.6 | 6.8 | 23.0 | 50.2 | 270.3 | 1212.4 | 6091.4 |
| in it, `apply` that ends a cycle | 236 | 247.1 | 245.8 | 270.3 | 335.9 | 425.1 | 425.1 | 425.1 |
| transaction of 128, while filling | 35944 | 2944.7 | 1736.7 | 6422.5 | 11010.0 | 16515.1 | 19922.9 | 22211.6 |

Slowest transactions, in milliseconds, and the second they ended at: 6.1 at 484.1, 6.1 at 408.2, 6.0 at 470.7, 6.0 at 288.3, 6.0 at 408.2, 5.9 at 90.6, 5.9 at 116.4, 5.9 at 484.2, 5.8 at 134.5, 5.6 at 95.6.

| | fill | steady |
|---|---|---|
| seconds | 108.2 | 519.2 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 22559 MiB | 48393 MiB |
| written, as Linux sent to the disk | 22603 MiB | 48486 MiB |
| read from the disk | 2742 MiB | 54003 MiB |
| CPU seconds, all threads | 131.1 | 491.3 |
| slowest transaction, milliseconds | 22.2 | 6.1 |

| steady | |
|---|---|
| records a second, elapsed | 15409 |
| records a second, in the engine | 15680 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 6.97 |
| files at the end | 280, 1946 MiB |
| memory at most | 311 MiB |
| calls of merge operators | 8360678 |
| read | 19826997 found, 1613036 missing, digest cc5fb5db24664927 |
| contents | 8186514 pairs, digest 77fb7136f8f488f6 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 631.5 s |
| of that, counted by Linux as waiting for a disk | 95.3 s |
| CPU time, all threads | 626.4 s |
| `nvme2n1`: read, written | 58111, 72357 MiB |
| speed, both ways | 217 MB/s |
| requests | 3820 a second, 55 KiB each |
| busy | 44% of the time |
| queue depth while busy | 1.8 |
