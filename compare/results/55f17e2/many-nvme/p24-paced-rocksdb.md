RocksDB, all phases: [("flushed bytes", 25597341022), ("compaction read bytes", 228341295964), ("compaction written bytes", 241557073173), ("write stall microseconds", 0), ("block cache hits", 96963318), ("block cache misses", 14380855)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-paced-rocksdb.csv batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4790779 | 112.4 | 67.6 | 589.8 | 1703.9 | 12905.6 |
| begin | 4790779 | 0.9 | 0.6 | 4.9 | 18.4 | 1950.0 |
| `get` that finds a value | 6887118 | 8.3 | 3.4 | 59.4 | 86.0 | 3026.4 |
| `get` that finds none | 984845 | 26.4 | 27.6 | 75.8 | 143.4 | 2260.6 |
| scan of a prefix | 1536172 | 46.5 | 42.0 | 143.4 | 286.7 | 1828.9 |
| buffer the writes of a record | 4800000 | 4.4 | 3.2 | 16.1 | 21.5 | 817.2 |
| commit | 4790779 | 74.9 | 34.8 | 483.3 | 1638.4 | 11486.3 |
| record, from arrival to commit | 4800000 | 180.7 | 124.9 | 688.1 | 4325.4 | 20413.8 |

Slowest transactions, in milliseconds, and the second they ended at: 8.4 at 52.9, 7.0 at 52.9, 7.0 at 35.3, 6.9 at 17.7, 6.8 at 61.7, 6.3 at 17.7, 6.2 at 97.0, 6.1 at 17.6, 5.8 at 17.6, 5.7 at 79.4.

| | fill | steady |
|---|---|---|
| seconds | 686.1 | 200.0 |
| received, keys and values | 95359 MiB | 4175 MiB |
| written, as the program asked | 231036 MiB | 17661 MiB |
| written, as Linux sent to the disk | 231112 MiB | 17665 MiB |
| read from the disk | 1395 MiB | 351 MiB |
| CPU seconds, all threads | 4072.6 | 570.2 |
| slowest transaction, milliseconds | 50.0 | 12.9 |

| steady | |
|---|---|
| records a second, elapsed | 23999 |
| records a second, in the engine | 213883 |
| bytes in a record | 912 |
| seconds to settle afterwards | 39.7 |
| CPU seconds to settle | 39.3 |
| written for each byte received, settled | 5.70 |
| files at the end | 368, 19459 MiB |
| memory at most | 3076 MiB |
| calls of merge operators | 63767690 |
| read | 11879474 found, 984845 missing, digest 477e25263ae31a9b |
| contents | 195618107 pairs, digest 32e68a31aa07dbb6 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 987.2 s |
| of that, counted by Linux as waiting for a disk | 1.9 s |
| CPU time, all threads | 4743.5 s |
| `nvme2n1`: read, written | 1847, 255961 MiB |
| speed, both ways | 274 MB/s |
| requests | 2196 a second, 122 KiB each |
| busy | 6% of the time |
| queue depth while busy | 10.2 |
