xf /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/slow-paced-xf.csv records=400000 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 77687 | 536.4 | 96.3 | 5767.2 | 23593.0 | 274287.1 |
| begin | 77687 | 3.7 | 4.1 | 20.0 | 21.5 | 213.8 |
| `get` that finds a value | 143465 | 41.2 | 4.9 | 933.9 | 1212.4 | 2781.2 |
| `get` that finds none | 20536 | 141.5 | 118.8 | 311.3 | 458.8 | 1299.6 |
| scan of a prefix | 32020 | 713.4 | 483.3 | 2293.8 | 3211.3 | 5051.4 |
| buffer the writes of a record | 100000 | 2.4 | 1.6 | 18.4 | 22.5 | 55.6 |
| commit | 77687 | 122.0 | 52.2 | 966.7 | 2949.1 | 274273.5 |
| in it, `apply` of a record | 99997 | 85.1 | 41.0 | 835.6 | 1638.4 | 61459.3 |
| in it, `apply` that ends a cycle | 3 | 239273.9 | 239075.3 | 249727.1 | 249727.1 | 249727.1 |
| in it, `publish` | 3 | 23259.0 | 23068.7 | 24542.5 | 24542.5 | 24542.5 |
| record, from arrival to commit | 100000 | 4310.3 | 270.3 | 96469.0 | 260046.8 | 301614.5 |

Slowest transactions, in milliseconds, and the second they ended at: 274.3 at 62.0, 267.8 at 28.2, 254.6 at 95.8, 61.5 at 18.0, 57.4 at 5.3, 55.5 at 27.8, 53.8 at 71.8, 53.6 at 22.9, 53.2 at 98.5, 52.5 at 24.8.

| | fill | steady |
|---|---|---|
| seconds | 391.0 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 23487 MiB | 565 MiB |
| written, as Linux sent to the disk | 23494 MiB | 565 MiB |
| read from the disk | 3160 MiB | 549 MiB |
| CPU seconds, all threads | 345.6 | 28.0 |
| slowest transaction, milliseconds | 282.1 | 274.3 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 2400 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.50 |
| files at the end | 1531 MiB |
| memory at most | 404 MiB |
| calls of merge operators | 4647536 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 504.9 s |
| of that, counted by Linux as waiting for a disk | 48.4 s |
| CPU time, all threads | 381.0 s |
| `nvme1n1`: read, written | 4699, 24209 MiB |
| speed, both ways | 60 MB/s |
| requests | 380 a second, 154 KiB each |
| busy | 15% of the time |
| queue depth while busy | 5.2 |
