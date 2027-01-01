/nvme/scratch/bench/store/0 first_cycle_from 62806
/nvme/scratch/bench/store/1 first_cycle_from 60075
/nvme/scratch/bench/store/2 first_cycle_from 57344
/nvme/scratch/bench/store/3 first_cycle_from 54614
/nvme/scratch/bench/store/4 first_cycle_from 51883
/nvme/scratch/bench/store/5 first_cycle_from 49152
/nvme/scratch/bench/store/6 first_cycle_from 46422
/nvme/scratch/bench/store/7 first_cycle_from 43691
/nvme/scratch/bench/store/8 first_cycle_from 40960
/nvme/scratch/bench/store/9 first_cycle_from 38230
/nvme/scratch/bench/store/10 first_cycle_from 35499
/nvme/scratch/bench/store/11 first_cycle_from 32768
/nvme/scratch/bench/store/12 first_cycle_from 30038
/nvme/scratch/bench/store/13 first_cycle_from 27307
/nvme/scratch/bench/store/14 first_cycle_from 24576
/nvme/scratch/bench/store/15 first_cycle_from 21846
/nvme/scratch/bench/store/16 first_cycle_from 19115
/nvme/scratch/bench/store/17 first_cycle_from 16384
/nvme/scratch/bench/store/18 first_cycle_from 13654
/nvme/scratch/bench/store/19 first_cycle_from 10923
/nvme/scratch/bench/store/20 first_cycle_from 8192
/nvme/scratch/bench/store/21 first_cycle_from 5462
/nvme/scratch/bench/store/22 first_cycle_from 2731
/nvme/scratch/bench/store/23 first_cycle_from 0
filled
xf /nvme/scratch/bench/store partitions=24 retained=100000 batch=32 rate=1000 records=200000 stagger=0 memory=96 helper=1 timeline=/nvme/scratch/results/p24-configstaggered-b2.csv

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4795800 | 30.5 | 12.8 | 46.1 | 278.5 | 434.2 | 737.3 | 16364.0 |
| begin | 4795800 | 1.3 | 0.9 | 1.5 | 2.6 | 57.3 | 385.0 | 7163.8 |
| `get` that finds a value | 6844370 | 5.1 | 1.6 | 18.9 | 51.2 | 135.2 | 286.7 | 11733.0 |
| `get` that finds none | 1027584 | 3.7 | 3.2 | 5.0 | 17.4 | 69.6 | 208.9 | 630.4 |
| scan of a prefix | 1536020 | 31.4 | 13.3 | 71.7 | 151.6 | 327.7 | 720.9 | 10416.6 |
| buffer the writes of a record | 4800000 | 0.7 | 0.4 | 1.2 | 3.4 | 7.9 | 65.5 | 632.6 |
| commit | 4795800 | 10.4 | 7.9 | 17.4 | 25.6 | 155.6 | 385.0 | 3864.2 |
| in it, `apply` of a record | 4799837 | 9.1 | 6.7 | 16.1 | 23.0 | 143.4 | 385.0 | 3863.2 |
| in it, `apply` that ends a cycle | 163 | 106.8 | 104.4 | 122.9 | 241.7 | 269.8 | 269.8 | 269.8 |
| record, from arrival to commit | 4800000 | 94.6 | 69.6 | 196.6 | 393.2 | 1015.8 | 3145.7 | 22840.5 |
| transaction of 128, while filling | 431392 | 11753.9 | 917.5 | 14680.1 | 205520.9 | 264241.2 | 301989.9 | 348801.0 |

Slowest transactions, in milliseconds, and the second they ended at: 10.6 at 0.1, 3.9 at 39.4, 3.8 at 121.1, 2.7 at 149.1, 1.9 at 149.1, 1.6 at 61.6, 1.6 at 0.1, 1.6 at 150.6, 1.5 at 149.1, 1.3 at 57.4.

| | fill | steady |
|---|---|---|
| seconds | 214.8 | 200.0 |
| received, keys and values | 47687 MiB | 4175 MiB |
| written, as the program asked | 117839 MiB | 14024 MiB |
| written, as Linux sent to the disk | 117901 MiB | 14031 MiB |
| read from the disk | 2621 MiB | 4415 MiB |
| CPU seconds, all threads | 862.7 | 210.1 |
| slowest transaction, milliseconds | 348.8 | 16.4 |

| steady | |
|---|---|
| records a second, elapsed | 24000 |
| records a second, in the engine | 787585 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 3.36 |
| files at the end | 3356, 13487 MiB |
| memory at most | 2537 MiB |
| calls of merge operators | 34714976 |
| read | 11836218 found, 1027584 missing, digest d2cbf313b2600a3d |
| contents | 99914685 pairs, digest a13fb8afd80ab0a4 |

| | |
|---|---|
| memory limit, and most used | 13G, 13312 MiB |
| time | 447.8 s |
| of that, counted by Linux as waiting for a disk | 155.0 s |
| CPU time, all threads | 1100.9 s |
| `nvme0n1`: read, written | 14186, 137022 MiB |
| speed, both ways | 354 MB/s |
| requests | 4433 a second, 78 KiB each |
| busy | 51% of the time |
| queue depth while busy | 45.9 |
