filled
RocksDB, all phases: [("flushed bytes", 13694993030), ("compaction read bytes", 80528737453), ("compaction written bytes", 83925462547), ("write stall microseconds", 2894781118), ("block cache hits", 51739053), ("block cache misses", 5544532)]
rocksdb /nvme/scratch/bench/store partitions=24 retained=100000 batch=32 rate=1000 records=200000 stagger=140000 split=1 timeline=/nvme/scratch/results/p24-rocksdb.csv

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4791614 | 33.5 | 13.6 | 79.9 | 278.5 | 516.1 | 1081.3 | 14884.8 |
| begin | 4791614 | 0.3 | 0.2 | 0.4 | 2.9 | 5.4 | 9.5 | 2219.7 |
| `get` that finds a value | 6845928 | 5.3 | 2.6 | 8.2 | 33.8 | 116.7 | 376.8 | 11042.4 |
| `get` that finds none | 1025949 | 15.6 | 6.7 | 31.2 | 46.1 | 233.5 | 655.4 | 6271.4 |
| scan of a prefix | 1535968 | 28.0 | 7.7 | 69.6 | 143.4 | 385.0 | 999.4 | 14665.1 |
| buffer the writes of a record | 4800000 | 2.3 | 1.3 | 4.5 | 9.0 | 14.1 | 135.2 | 6549.6 |
| commit | 4791614 | 11.1 | 6.7 | 24.1 | 36.9 | 131.1 | 606.2 | 12665.8 |
| record, from arrival to commit | 4800000 | 97.5 | 69.6 | 155.6 | 409.6 | 2031.6 | 8388.6 | 25433.9 |
| transaction of 128, while filling | 443960 | 8705.3 | 1212.4 | 4456.4 | 20447.2 | 1711276.0 | 1979711.5 | 2153473.0 |

Slowest transactions, in milliseconds, and the second they ended at: 12.9 at 0.6, 8.9 at 30.2, 7.7 at 25.8, 6.7 at 0.5, 6.5 at 25.8, 5.5 at 0.5, 5.4 at 25.2, 3.7 at 28.6, 2.2 at 28.9, 2.1 at 0.7.

| | fill | steady |
|---|---|---|
| seconds | 197.5 | 200.0 |
| received, keys and values | 49086 MiB | 4175 MiB |
| written, as the program asked | 75037 MiB | 15595 MiB |
| written, as Linux sent to the disk | 75060 MiB | 15599 MiB |
| read from the disk | 5351 MiB | 3256 MiB |
| CPU seconds, all threads | 994.5 | 290.3 |
| slowest transaction, milliseconds | 2153.5 | 14.9 |

| steady | |
|---|---|
| records a second, elapsed | 23999 |
| records a second, in the engine | 717870 |
| bytes in a record | 912 |
| seconds to settle afterwards | 19.4 |
| CPU seconds to settle | 19.0 |
| written for each byte received, settled | 4.33 |
| files at the end | 367, 10072 MiB |
| memory at most | 3062 MiB |
| calls of merge operators | 34218879 |
| read | 11837768 found, 1025949 missing, digest 7b496a2c9d26bd2d |
| contents | 99979498 pairs, digest e4228e7fd1b85600 |

| | |
|---|---|
| memory limit, and most used | 13G, 12946 MiB |
| time | 440.6 s |
| of that, counted by Linux as waiting for a disk | 2.9 s |
| CPU time, all threads | 1326.7 s |
| `nvme0n1`: read, written | 9772, 97947 MiB |
| speed, both ways | 256 MB/s |
| requests | 2270 a second, 110 KiB each |
| busy | 7% of the time |
| queue depth while busy | 4.4 |
