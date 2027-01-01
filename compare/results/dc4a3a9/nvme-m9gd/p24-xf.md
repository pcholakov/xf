filled
xf /nvme/scratch/bench/store partitions=24 retained=100000 batch=32 rate=1000 records=200000 stagger=140000 memory=96 helper=1 timeline=/nvme/scratch/results/p24-xf.csv

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4788462 | 33.1 | 14.1 | 54.3 | 286.7 | 475.1 | 1114.1 | 16698.7 |
| begin | 4788462 | 1.4 | 1.0 | 1.5 | 3.9 | 88.1 | 409.6 | 7802.6 |
| `get` that finds a value | 6845928 | 5.3 | 1.9 | 20.0 | 38.9 | 163.8 | 352.3 | 5574.3 |
| `get` that finds none | 1025949 | 4.5 | 3.9 | 5.9 | 20.5 | 104.4 | 294.9 | 1610.9 |
| scan of a prefix | 1535968 | 32.7 | 14.3 | 71.7 | 167.9 | 368.6 | 1032.2 | 5637.9 |
| buffer the writes of a record | 4800000 | 0.8 | 0.5 | 1.4 | 3.8 | 10.2 | 106.5 | 1105.3 |
| commit | 4788462 | 11.8 | 8.7 | 20.0 | 34.8 | 229.4 | 540.7 | 16696.1 |
| in it, `apply` of a record | 4799838 | 10.4 | 7.3 | 18.4 | 29.7 | 221.2 | 507.9 | 16694.6 |
| in it, `apply` that ends a cycle | 162 | 117.5 | 106.5 | 131.1 | 245.8 | 1382.4 | 1382.4 | 1382.4 |
| record, from arrival to commit | 4800000 | 106.9 | 73.7 | 221.2 | 483.3 | 1867.8 | 3866.6 | 16753.0 |
| transaction of 128, while filling | 443960 | 11732.5 | 933.9 | 14155.8 | 205520.9 | 260046.8 | 301989.9 | 343911.4 |

Slowest transactions, in milliseconds, and the second they ended at: 3.9 at 92.5, 3.6 at 73.9, 3.2 at 199.3, 3.1 at 92.5, 3.0 at 92.5, 3.0 at 87.7, 3.0 at 93.7, 2.9 at 92.5, 2.8 at 191.9, 2.0 at 0.0.

| | fill | steady |
|---|---|---|
| seconds | 222.1 | 200.0 |
| received, keys and values | 49086 MiB | 4175 MiB |
| written, as the program asked | 122251 MiB | 14240 MiB |
| written, as Linux sent to the disk | 122315 MiB | 14248 MiB |
| read from the disk | 3587 MiB | 4020 MiB |
| CPU seconds, all threads | 907.4 | 225.9 |
| slowest transaction, milliseconds | 343.9 | 16.7 |

| steady | |
|---|---|
| records a second, elapsed | 24000 |
| records a second, in the engine | 726526 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 3.41 |
| files at the end | 3424, 13760 MiB |
| memory at most | 2640 MiB |
| calls of merge operators | 35928955 |
| read | 11837768 found, 1025949 missing, digest 7b496a2c9d26bd2d |
| contents | 99979498 pairs, digest e4228e7fd1b85600 |

| | |
|---|---|
| memory limit, and most used | 13G, 13312 MiB |
| time | 455.6 s |
| of that, counted by Linux as waiting for a disk | 164.2 s |
| CPU time, all threads | 1162.4 s |
| `nvme0n1`: read, written | 11509, 140514 MiB |
| speed, both ways | 350 MB/s |
| requests | 4151 a second, 82 KiB each |
| busy | 50% of the time |
| queue depth while busy | 48.5 |
