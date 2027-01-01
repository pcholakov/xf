filled
xf /nvme/scratch/bench/store partitions=24 retained=100000 batch=32 rate=1000 records=200000 stagger=0 memory=96 helper=1 timeline=/nvme/scratch/results/p24-aligned-a1.csv

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4718198 | 37.4 | 12.0 | 42.0 | 286.7 | 1966.1 | 16777.2 | 96938.5 |
| begin | 4718198 | 1.6 | 0.9 | 1.4 | 1.8 | 7.7 | 1572.9 | 20811.7 |
| `get` that finds a value | 6844370 | 6.2 | 1.6 | 18.4 | 52.2 | 127.0 | 4325.4 | 38029.5 |
| `get` that finds none | 1027584 | 3.5 | 3.2 | 4.9 | 8.4 | 31.7 | 124.9 | 7321.8 |
| scan of a prefix | 1536020 | 42.6 | 13.6 | 67.6 | 139.3 | 3866.6 | 18350.1 | 34758.4 |
| buffer the writes of a record | 4800000 | 0.7 | 0.4 | 1.2 | 3.4 | 7.4 | 25.1 | 9665.7 |
| commit | 4718198 | 11.5 | 7.6 | 17.4 | 24.1 | 86.0 | 5242.9 | 60870.9 |
| in it, `apply` of a record | 4799856 | 10.1 | 6.3 | 15.6 | 22.0 | 75.8 | 4980.7 | 41039.5 |
| in it, `apply` that ends a cycle | 144 | 99.5 | 98.3 | 112.6 | 155.6 | 288.5 | 288.5 | 288.5 |
| record, from arrival to commit | 4800000 | 259.1 | 67.6 | 188.4 | 4718.6 | 27787.3 | 73400.3 | 132934.1 |
| transaction of 128, while filling | 431392 | 11754.5 | 917.5 | 19922.9 | 197132.3 | 268435.5 | 327155.7 | 416002.7 |

Slowest transactions, in milliseconds, and the second they ended at: 62.0 at 0.3, 59.8 at 0.4, 47.4 at 0.2, 34.3 at 0.1, 31.7 at 88.1, 27.3 at 0.1, 25.1 at 146.0, 24.6 at 175.3, 22.6 at 86.9, 22.2 at 58.5.

| | fill | steady |
|---|---|---|
| seconds | 216.1 | 200.0 |
| received, keys and values | 47687 MiB | 4175 MiB |
| written, as the program asked | 118272 MiB | 12616 MiB |
| written, as Linux sent to the disk | 118334 MiB | 12622 MiB |
| read from the disk | 2113 MiB | 4414 MiB |
| CPU seconds, all threads | 872.7 | 202.1 |
| slowest transaction, milliseconds | 416.0 | 96.9 |

| steady | |
|---|---|
| records a second, elapsed | 24000 |
| records a second, in the engine | 652213 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 3.02 |
| files at the end | 3328, 13423 MiB |
| memory at most | 2543 MiB |
| calls of merge operators | 34669943 |
| read | 11836218 found, 1027584 missing, digest d2cbf313b2600a3d |
| contents | 99914685 pairs, digest a13fb8afd80ab0a4 |

| | |
|---|---|
| memory limit, and most used | 13G, 13312 MiB |
| time | 449.4 s |
| of that, counted by Linux as waiting for a disk | 142.0 s |
| CPU time, all threads | 1102.6 s |
| `nvme0n1`: read, written | 10560, 137721 MiB |
| speed, both ways | 346 MB/s |
| requests | 4132 a second, 82 KiB each |
| busy | 51% of the time |
| queue depth while busy | 47.5 |
