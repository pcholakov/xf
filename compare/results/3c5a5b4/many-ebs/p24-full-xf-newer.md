xf /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=results/ebs/p24-full-xf-newer.csv helper=1 batch=2 records=500000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 6000000 | 429.1 | 34.8 | 11010.0 | 26214.4 | 139973.0 |
| begin | 6000000 | 0.9 | 0.5 | 1.6 | 16.4 | 7326.0 |
| `get` that finds a value | 17221225 | 24.0 | 1.8 | 46.1 | 5636.1 | 27904.5 |
| `get` that finds none | 2458752 | 6.4 | 2.8 | 26.1 | 434.2 | 25541.7 |
| scan of a prefix | 3840052 | 433.6 | 23.6 | 11534.3 | 21495.8 | 50511.7 |
| buffer the writes of a record | 12000000 | 1.6 | 0.8 | 7.8 | 19.5 | 6240.7 |
| commit | 6000000 | 75.9 | 24.1 | 229.4 | 12320.8 | 139960.5 |
| in it, `apply` of a record | 11999664 | 37.3 | 8.7 | 77.8 | 4456.4 | 139895.3 |
| in it, `apply` that ends a cycle | 336 | 356.3 | 319.5 | 1605.6 | 2360.0 | 2360.0 |

Slowest transactions, in milliseconds, and the second they ended at: 76.5 at 51.2, 74.8 at 50.4, 74.7 at 33.4, 74.7 at 35.1, 74.4 at 52.0, 72.4 at 50.8, 71.9 at 0.2, 70.7 at 52.2, 69.2 at 51.6, 68.5 at 94.2.

| | fill | steady |
|---|---|---|
| seconds | 670.8 | 115.3 |
| received, keys and values | 95359 MiB | 10438 MiB |
| written, as the program asked | 323193 MiB | 42406 MiB |
| written, as Linux sent to the disk | 323808 MiB | 42487 MiB |
| read from the disk | 5699 MiB | 13269 MiB |
| CPU seconds, all threads | 4202.4 | 854.9 |
| slowest transaction, milliseconds | 296.2 | 140.0 |

| steady | |
|---|---|
| records a second, elapsed | 104041 |
| records a second, in the engine | 111849 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.07 |
| files at the end | 6346, 25449 MiB |
| memory at most | 6061 MiB |
| calls of merge operators | 71057805 |
| read | 29701177 found, 2458752 missing, digest 7278d8d1698e9653 |
| contents | 195720655 pairs, digest 056378f4c15212f1 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 890.6 s |
| of that, counted by Linux as waiting for a disk | 523.7 s |
| CPU time, all threads | 5119.2 s |
| `nvme1n1`: read, written | 27436, 373329 MiB |
| speed, both ways | 472 MB/s |
| requests | 3071 a second, 150 KiB each |
| busy | 95% of the time |
| queue depth while busy | 26.2 |
