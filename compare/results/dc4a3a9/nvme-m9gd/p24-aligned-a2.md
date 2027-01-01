filled
xf /nvme/scratch/bench/store partitions=24 retained=100000 batch=32 rate=1000 records=200000 stagger=0 memory=96 helper=1 timeline=/nvme/scratch/results/p24-aligned-a2.csv

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4738821 | 38.4 | 13.6 | 48.1 | 294.9 | 1441.8 | 15728.6 | 69161.2 |
| begin | 4738821 | 1.6 | 0.9 | 1.5 | 1.9 | 25.6 | 1343.5 | 15332.5 |
| `get` that finds a value | 6844370 | 6.6 | 1.8 | 20.0 | 61.4 | 139.3 | 3801.1 | 31194.6 |
| `get` that finds none | 1027584 | 4.3 | 3.8 | 5.6 | 12.3 | 47.1 | 196.6 | 17374.0 |
| scan of a prefix | 1536020 | 41.5 | 14.1 | 69.6 | 147.5 | 3014.7 | 17825.8 | 29233.3 |
| buffer the writes of a record | 4800000 | 0.7 | 0.5 | 1.3 | 3.6 | 8.2 | 50.2 | 17611.6 |
| commit | 4738821 | 12.2 | 8.2 | 18.9 | 27.6 | 151.6 | 3670.0 | 53173.1 |
| in it, `apply` of a record | 4799856 | 10.7 | 6.9 | 17.4 | 24.6 | 184.3 | 3604.5 | 28209.7 |
| in it, `apply` that ends a cycle | 144 | 201.6 | 102.4 | 213.0 | 3080.2 | 5762.8 | 5762.8 | 5762.8 |
| record, from arrival to commit | 4800000 | 205.7 | 67.6 | 180.2 | 2359.3 | 23068.7 | 60817.4 | 111486.4 |
| transaction of 128, while filling | 431392 | 11811.5 | 933.9 | 14680.1 | 205520.9 | 264241.2 | 310378.5 | 383700.1 |

Slowest transactions, in milliseconds, and the second they ended at: 46.9 at 0.2, 38.9 at 59.0, 36.5 at 0.3, 32.8 at 29.4, 28.6 at 0.2, 26.9 at 0.3, 26.7 at 0.2, 25.2 at 177.0, 23.9 at 59.1, 22.8 at 147.2.

| | fill | steady |
|---|---|---|
| seconds | 216.5 | 200.0 |
| received, keys and values | 47687 MiB | 4175 MiB |
| written, as the program asked | 118299 MiB | 12586 MiB |
| written, as Linux sent to the disk | 118362 MiB | 12592 MiB |
| read from the disk | 3254 MiB | 4317 MiB |
| CPU seconds, all threads | 885.0 | 215.1 |
| slowest transaction, milliseconds | 383.7 | 69.2 |

| steady | |
|---|---|
| records a second, elapsed | 24000 |
| records a second, in the engine | 632712 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 3.02 |
| files at the end | 3328, 13423 MiB |
| memory at most | 2539 MiB |
| calls of merge operators | 34669943 |
| read | 11836218 found, 1027584 missing, digest d2cbf313b2600a3d |
| contents | 99914685 pairs, digest a13fb8afd80ab0a4 |

| | |
|---|---|
| memory limit, and most used | 13G, 13312 MiB |
| time | 450.0 s |
| of that, counted by Linux as waiting for a disk | 161.8 s |
| CPU time, all threads | 1128.4 s |
| `nvme0n1`: read, written | 12728, 134535 MiB |
| speed, both ways | 343 MB/s |
| requests | 4136 a second, 81 KiB each |
| busy | 53% of the time |
| queue depth while busy | 46.8 |
