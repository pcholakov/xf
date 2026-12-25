xf /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=results/ebs/p24-full-xf.csv helper=1 batch=2 records=500000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 6000000 | 432.7 | 39.9 | 10485.8 | 25690.1 | 110439.4 |
| begin | 6000000 | 1.2 | 0.9 | 2.0 | 17.9 | 7961.7 |
| `get` that finds a value | 17221225 | 24.2 | 2.1 | 48.1 | 5374.0 | 31763.2 |
| `get` that finds none | 2458752 | 6.7 | 3.0 | 25.6 | 573.4 | 24240.9 |
| scan of a prefix | 3840052 | 427.6 | 24.6 | 11010.0 | 21495.8 | 49938.3 |
| buffer the writes of a record | 12000000 | 1.6 | 0.8 | 7.8 | 20.0 | 6506.8 |
| commit | 6000000 | 82.3 | 27.6 | 319.5 | 12845.1 | 110434.5 |
| in it, `apply` of a record | 11999664 | 40.3 | 10.0 | 81.9 | 5505.0 | 110378.4 |
| in it, `apply` that ends a cycle | 336 | 310.8 | 286.7 | 1278.0 | 1552.8 | 1552.8 |

Slowest transactions, in milliseconds, and the second they ended at: 87.1 at 0.1, 67.6 at 28.0, 67.4 at 36.5, 57.9 at 28.5, 56.2 at 36.9, 55.3 at 65.7, 52.6 at 0.3, 52.4 at 53.7, 52.2 at 6.5, 52.0 at 53.7.

| | fill | steady |
|---|---|---|
| seconds | 670.4 | 116.2 |
| received, keys and values | 95359 MiB | 10438 MiB |
| written, as the program asked | 323176 MiB | 42424 MiB |
| written, as Linux sent to the disk | 323791 MiB | 42505 MiB |
| read from the disk | 5774 MiB | 13421 MiB |
| CPU seconds, all threads | 4357.6 | 892.2 |
| slowest transaction, milliseconds | 307.0 | 110.4 |

| steady | |
|---|---|
| records a second, elapsed | 103248 |
| records a second, in the engine | 110931 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.07 |
| files at the end | 6346, 25449 MiB |
| memory at most | 6073 MiB |
| calls of merge operators | 71057805 |
| read | 29701177 found, 2458752 missing, digest 7278d8d1698e9653 |
| contents | 195720655 pairs, digest 056378f4c15212f1 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 942.8 s |
| of that, counted by Linux as waiting for a disk | 534.5 s |
| CPU time, all threads | 5345.7 s |
| `nvme1n1`: read, written | 27593, 372988 MiB |
| speed, both ways | 446 MB/s |
| requests | 3002 a second, 145 KiB each |
| busy | 91% of the time |
| queue depth while busy | 27.1 |
