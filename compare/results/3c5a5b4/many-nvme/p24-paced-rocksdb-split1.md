RocksDB, all phases: [("flushed bytes", 25474207935), ("compaction read bytes", 152497533462), ("compaction written bytes", 155115562530), ("write stall microseconds", 2106621392), ("block cache hits", 95199598), ("block cache misses", 10689390)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-paced-rocksdb-split1.csv split=1 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4797455 | 42.1 | 14.6 | 352.3 | 491.5 | 5843.5 |
| begin | 4797455 | 0.5 | 0.4 | 1.8 | 5.6 | 975.5 |
| `get` that finds a value | 6887118 | 6.6 | 2.8 | 46.1 | 73.7 | 4109.1 |
| `get` that finds none | 984845 | 21.7 | 25.6 | 62.5 | 135.2 | 4321.4 |
| scan of a prefix | 1536172 | 43.5 | 35.8 | 131.1 | 200.7 | 4516.0 |
| buffer the writes of a record | 4800000 | 3.1 | 1.8 | 10.5 | 20.5 | 4103.6 |
| commit | 4797455 | 10.6 | 6.8 | 34.8 | 51.2 | 3046.2 |
| record, from arrival to commit | 4800000 | 100.0 | 71.7 | 417.8 | 786.4 | 7421.2 |

Slowest transactions, in milliseconds, and the second they ended at: 2.7 at 106.3, 2.3 at 71.0, 1.4 at 17.6, 1.4 at 35.6, 1.4 at 79.4, 1.3 at 194.0, 1.3 at 105.8, 1.3 at 158.8, 1.2 at 70.5, 1.2 at 26.5.

| | fill | steady |
|---|---|---|
| seconds | 280.3 | 200.0 |
| received, keys and values | 95359 MiB | 4175 MiB |
| written, as the program asked | 152345 MiB | 18714 MiB |
| written, as Linux sent to the disk | 152392 MiB | 18719 MiB |
| read from the disk | 2766 MiB | 765 MiB |
| CPU seconds, all threads | 3333.1 | 398.4 |
| slowest transaction, milliseconds | 1806.0 | 5.8 |

| steady | |
|---|---|
| records a second, elapsed | 23999 |
| records a second, in the engine | 570526 |
| bytes in a record | 912 |
| seconds to settle afterwards | 8.5 |
| CPU seconds to settle | 8.3 |
| written for each byte received, settled | 4.77 |
| files at the end | 530, 19360 MiB |
| memory at most | 3345 MiB |
| calls of merge operators | 63767690 |
| read | 11879474 found, 984845 missing, digest 477e25263ae31a9b |
| contents | 195618107 pairs, digest 32e68a31aa07dbb6 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 551.6 s |
| of that, counted by Linux as waiting for a disk | 3.4 s |
| CPU time, all threads | 3800.6 s |
| `nvme2n1`: read, written | 4178, 173406 MiB |
| speed, both ways | 338 MB/s |
| requests | 2740 a second, 120 KiB each |
| busy | 7% of the time |
| queue depth while busy | 9.4 |
