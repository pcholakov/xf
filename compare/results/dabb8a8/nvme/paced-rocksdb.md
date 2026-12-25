RocksDB, all phases: [("flushed bytes", 1113815241), ("compaction read bytes", 10797035722), ("compaction written bytes", 11221368680), ("write stall microseconds", 0), ("block cache hits", 4742450), ("block cache misses", 738608)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/paced-rocksdb.csv statistics=results/nvme/paced-rocksdb.txt records=400000 batch=32 rate=4000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 392585 | 43.0 | 10.2 | 491.5 | 950.3 | 4816.8 |
| begin | 392585 | 0.3 | 0.3 | 0.7 | 3.5 | 698.5 |
| `get` that finds a value | 573967 | 6.3 | 1.9 | 53.2 | 327.7 | 841.5 |
| `get` that finds none | 82025 | 25.9 | 21.5 | 286.7 | 409.6 | 1325.7 |
| scan of a prefix | 127988 | 55.1 | 31.7 | 344.1 | 491.5 | 2101.9 |
| buffer the writes of a record | 400000 | 2.5 | 1.4 | 9.7 | 18.4 | 118.6 |
| commit | 392585 | 7.5 | 4.6 | 28.7 | 46.1 | 1362.9 |
| record, from arrival to commit | 400000 | 112.9 | 65.5 | 720.9 | 1605.6 | 8624.6 |

Slowest transactions, in milliseconds, and the second they ended at: 4.8 at 0.0, 3.9 at 0.0, 3.3 at 0.0, 3.2 at 0.0, 2.6 at 89.9, 2.4 at 0.0, 2.3 at 89.7, 2.1 at 1.9, 2.0 at 1.9, 2.0 at 0.6.

| | fill | steady |
|---|---|---|
| seconds | 53.5 | 100.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9727 MiB | 2036 MiB |
| written, as Linux sent to the disk | 9730 MiB | 2037 MiB |
| read from the disk | 1811 MiB | 1579 MiB |
| CPU seconds, all threads | 112.1 | 31.6 |
| slowest transaction, milliseconds | 7.0 | 4.8 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 23671 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 5.86 |
| files at the end | 800 MiB |
| memory at most | 277 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 157.5 s |
| of that, counted by Linux as waiting for a disk | 6.0 s |
| CPU time, all threads | 146.5 s |
| `nvme2n1`: read, written | 3737, 11844 MiB |
| speed, both ways | 104 MB/s |
| requests | 1135 a second, 89 KiB each |
| busy | 8% of the time |
| queue depth while busy | 2.7 |
