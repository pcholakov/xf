filled
RocksDB, all phases: [("flushed bytes", 1507787781), ("compaction read bytes", 19014679104), ("compaction written bytes", 19313829056), ("write stall microseconds", 0), ("block cache hits", 9568276), ("block cache misses", 1747440)]
rocksdb /nvme/scratch/bench/store retained=200000 records=2000000 batch=2 timeline=/nvme/scratch/results/long-rocksdb.csv

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 1000000 | 65.5 | 18.9 | 241.7 | 442.4 | 688.1 | 884.7 | 2423.1 |
| begin | 1000000 | 0.1 | 0.1 | 0.1 | 0.2 | 0.4 | 11.0 | 33.8 |
| `get` that finds a value | 2872533 | 4.5 | 1.1 | 21.5 | 39.9 | 124.9 | 176.1 | 1209.8 |
| `get` that finds none | 407481 | 18.6 | 20.0 | 29.7 | 120.8 | 167.9 | 327.7 | 433.9 |
| scan of a prefix | 640024 | 45.6 | 31.2 | 110.6 | 155.6 | 270.3 | 401.4 | 1344.3 |
| buffer the writes of a record | 2000000 | 2.2 | 1.3 | 4.5 | 9.0 | 17.4 | 28.7 | 64.9 |
| commit | 1000000 | 11.2 | 10.0 | 20.5 | 32.8 | 47.1 | 143.4 | 981.7 |
| transaction of 128, while filling | 35944 | 1208.7 | 1212.4 | 1474.6 | 1867.8 | 2752.5 | 4456.4 | 5691.3 |

Slowest transactions, in milliseconds, and the second they ended at: 2.4 at 21.9, 2.3 at 22.0, 1.6 at 22.0, 1.5 at 12.4, 1.5 at 12.4, 1.5 at 19.6, 1.4 at 19.3, 1.4 at 12.2, 1.4 at 12.3, 1.4 at 12.4.

| | fill | steady |
|---|---|---|
| seconds | 53.3 | 66.5 |
| received, keys and values | 3973 MiB | 1740 MiB |
| written, as the program asked | 10381 MiB | 8399 MiB |
| written, as Linux sent to the disk | 10384 MiB | 8401 MiB |
| read from the disk | 2294 MiB | 8430 MiB |
| CPU seconds, all threads | 110.0 | 122.6 |
| slowest transaction, milliseconds | 5.7 | 2.4 |

| steady | |
|---|---|
| records a second, elapsed | 30093 |
| records a second, in the engine | 30525 |
| bytes in a record | 912 |
| seconds to settle afterwards | 10.5 |
| CPU seconds to settle | 9.7 |
| written for each byte received, settled | 5.45 |
| files at the end | 22, 787 MiB |
| memory at most | 235 MiB |
| calls of merge operators | 3946694 |
| read | 4952611 found, 407481 missing, digest 58e1e75f727c3f5b |
| contents | 8169639 pairs, digest 81af51ea2349ed09 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 132.7 s |
| of that, counted by Linux as waiting for a disk | 6.7 s |
| CPU time, all threads | 244.3 s |
| `nvme0n1`: read, written | 12096, 19922 MiB |
| speed, both ways | 253 MB/s |
| requests | 3354 a second, 74 KiB each |
| busy | 17% of the time |
| queue depth while busy | 1.8 |
