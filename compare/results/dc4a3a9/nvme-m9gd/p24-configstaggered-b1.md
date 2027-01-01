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
xf /nvme/scratch/bench/store partitions=24 retained=100000 batch=32 rate=1000 records=200000 stagger=0 memory=96 helper=1 timeline=/nvme/scratch/results/p24-configstaggered-b1.csv

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4788945 | 33.0 | 13.3 | 51.2 | 319.5 | 540.7 | 1278.0 | 12377.8 |
| begin | 4788945 | 1.4 | 0.9 | 1.5 | 3.3 | 94.2 | 393.2 | 8298.4 |
| `get` that finds a value | 6844370 | 5.5 | 1.7 | 19.5 | 84.0 | 176.1 | 385.0 | 5946.0 |
| `get` that finds none | 1027584 | 4.1 | 3.4 | 5.1 | 22.0 | 116.7 | 270.3 | 1280.3 |
| scan of a prefix | 1536020 | 33.9 | 13.6 | 84.0 | 200.7 | 409.6 | 1212.4 | 9835.1 |
| buffer the writes of a record | 4800000 | 0.8 | 0.5 | 1.3 | 3.8 | 18.4 | 155.6 | 3347.0 |
| commit | 4788945 | 11.3 | 8.2 | 18.4 | 34.8 | 225.3 | 557.1 | 12340.7 |
| in it, `apply` of a record | 4799837 | 9.9 | 6.9 | 16.9 | 28.7 | 217.1 | 540.7 | 5313.2 |
| in it, `apply` that ends a cycle | 163 | 111.4 | 104.4 | 127.0 | 303.1 | 454.8 | 454.8 | 454.8 |
| record, from arrival to commit | 4800000 | 110.0 | 73.7 | 225.3 | 475.1 | 1933.3 | 6291.5 | 22103.3 |
| transaction of 128, while filling | 431392 | 12239.4 | 983.0 | 20971.5 | 201326.6 | 268435.5 | 318767.1 | 437431.6 |

Slowest transactions, in milliseconds, and the second they ended at: 8.9 at 167.0, 4.3 at 27.4, 4.2 at 172.2, 3.8 at 0.0, 3.6 at 106.5, 3.5 at 4.2, 3.3 at 105.1, 2.5 at 4.2, 2.4 at 124.1, 2.3 at 60.3.

| | fill | steady |
|---|---|---|
| seconds | 224.6 | 200.0 |
| received, keys and values | 47687 MiB | 4175 MiB |
| written, as the program asked | 117839 MiB | 14024 MiB |
| written, as Linux sent to the disk | 117901 MiB | 14031 MiB |
| read from the disk | 4445 MiB | 4617 MiB |
| CPU seconds, all threads | 881.0 | 214.4 |
| slowest transaction, milliseconds | 437.4 | 12.4 |

| steady | |
|---|---|
| records a second, elapsed | 24000 |
| records a second, in the engine | 728209 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 3.36 |
| files at the end | 3356, 13487 MiB |
| memory at most | 2540 MiB |
| calls of merge operators | 34714976 |
| read | 11836218 found, 1027584 missing, digest d2cbf313b2600a3d |
| contents | 99914685 pairs, digest a13fb8afd80ab0a4 |

| | |
|---|---|
| memory limit, and most used | 13G, 13312 MiB |
| time | 458.2 s |
| of that, counted by Linux as waiting for a disk | 134.7 s |
| CPU time, all threads | 1123.7 s |
| `nvme0n1`: read, written | 16745, 145587 MiB |
| speed, both ways | 371 MB/s |
| requests | 4663 a second, 78 KiB each |
| busy | 53% of the time |
| queue depth while busy | 41.9 |
