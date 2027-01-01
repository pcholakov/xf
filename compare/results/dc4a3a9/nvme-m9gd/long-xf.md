filled
xf /nvme/scratch/bench/store retained=200000 records=2000000 batch=2 helper=1 timeline=/nvme/scratch/results/long-xf.csv

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 1000000 | 43.8 | 13.6 | 143.4 | 393.2 | 868.4 | 2162.7 | 3104.4 |
| begin | 1000000 | 0.6 | 0.5 | 0.5 | 0.6 | 12.5 | 385.0 | 731.2 |
| `get` that finds a value | 2872533 | 3.2 | 0.8 | 14.6 | 21.5 | 108.5 | 401.4 | 943.5 |
| `get` that finds none | 407481 | 1.8 | 1.5 | 2.0 | 4.4 | 24.6 | 204.8 | 753.7 |
| scan of a prefix | 640024 | 25.2 | 10.0 | 55.3 | 124.9 | 417.8 | 655.4 | 1066.7 |
| buffer the writes of a record | 2000000 | 0.5 | 0.3 | 1.2 | 2.6 | 4.2 | 21.0 | 105.3 |
| commit | 1000000 | 16.1 | 9.0 | 15.9 | 278.5 | 802.8 | 2162.7 | 3097.4 |
| in it, `apply` of a record | 1999932 | 7.4 | 3.2 | 8.1 | 26.1 | 655.4 | 1769.5 | 3089.7 |
| in it, `apply` that ends a cycle | 68 | 137.5 | 135.2 | 151.6 | 166.8 | 166.8 | 166.8 | 166.8 |
| transaction of 128, while filling | 35944 | 1511.5 | 868.4 | 3407.9 | 6422.5 | 8257.5 | 9699.3 | 10458.5 |

Slowest transactions, in milliseconds, and the second they ended at: 3.1 at 37.8, 3.0 at 2.3, 3.0 at 10.5, 3.0 at 18.8, 3.0 at 19.4, 3.0 at 8.4, 3.0 at 34.6, 2.9 at 36.6, 2.9 at 41.6, 2.8 at 27.3.

| | fill | steady |
|---|---|---|
| seconds | 55.5 | 44.6 |
| received, keys and values | 3973 MiB | 1740 MiB |
| written, as the program asked | 11550 MiB | 6464 MiB |
| written, as Linux sent to the disk | 11555 MiB | 6467 MiB |
| read from the disk | 122 MiB | 1510 MiB |
| CPU seconds, all threads | 73.5 | 64.5 |
| slowest transaction, milliseconds | 10.5 | 3.1 |

| steady | |
|---|---|
| records a second, elapsed | 44860 |
| records a second, in the engine | 45701 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 3.72 |
| files at the end | 265, 1081 MiB |
| memory at most | 185 MiB |
| calls of merge operators | 4040727 |
| read | 4952611 found, 407481 missing, digest 58e1e75f727c3f5b |
| contents | 8169639 pairs, digest 81af51ea2349ed09 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 102.8 s |
| of that, counted by Linux as waiting for a disk | 2.5 s |
| CPU time, all threads | 140.7 s |
| `nvme0n1`: read, written | 1956, 18335 MiB |
| speed, both ways | 207 MB/s |
| requests | 2445 a second, 83 KiB each |
| busy | 9% of the time |
| queue depth while busy | 5.1 |
