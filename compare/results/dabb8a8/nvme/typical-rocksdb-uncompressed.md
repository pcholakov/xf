RocksDB, all phases: [("flushed bytes", 1943379293), ("compaction read bytes", 19811155752), ("compaction written bytes", 20647770004), ("write stall microseconds", 117987), ("block cache hits", 5133223), ("block cache misses", 740511)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/typical-rocksdb-uncompressed.csv statistics=results/nvme/typical-rocksdb-uncompressed.txt records=400000 compression=0 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 95.0 | 21.5 | 868.4 | 1409.0 | 2740.5 |
| begin | 200000 | 0.2 | 0.2 | 1.0 | 1.3 | 22.4 |
| `get` that finds a value | 573967 | 7.9 | 1.4 | 188.4 | 401.4 | 840.4 |
| `get` that finds none | 82025 | 34.0 | 15.1 | 360.4 | 499.7 | 1034.0 |
| scan of a prefix | 127988 | 62.2 | 20.5 | 434.2 | 688.1 | 1021.9 |
| buffer the writes of a record | 400000 | 2.7 | 1.5 | 12.0 | 21.0 | 137.4 |
| commit | 200000 | 12.8 | 11.0 | 43.0 | 58.4 | 1202.5 |

Slowest transactions, in milliseconds, and the second they ended at: 2.7 at 8.4, 2.6 at 8.0, 2.5 at 11.2, 2.5 at 10.2, 2.3 at 11.5, 2.3 at 11.2, 2.2 at 7.9, 2.2 at 11.3, 2.2 at 10.7, 2.2 at 15.1.

| | fill | steady |
|---|---|---|
| seconds | 56.8 | 19.3 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 18000 MiB | 2517 MiB |
| written, as Linux sent to the disk | 18005 MiB | 2517 MiB |
| read from the disk | 6547 MiB | 4293 MiB |
| CPU seconds, all threads | 95.4 | 18.9 |
| slowest transaction, milliseconds | 87.5 | 2.7 |

| steady | |
|---|---|
| records a second, elapsed | 20695 |
| records a second, in the engine | 21063 |
| bytes in a record | 912 |
| seconds to settle afterwards | 5.2 |
| written for each byte received, settled | 10.20 |
| files at the end | 1547 MiB |
| memory at most | 252 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 87.8 s |
| of that, counted by Linux as waiting for a disk | 11.3 s |
| CPU time, all threads | 120.4 s |
| `nvme2n1`: read, written | 13014, 21603 MiB |
| speed, both ways | 413 MB/s |
| requests | 4362 a second, 93 KiB each |
| busy | 39% of the time |
| queue depth while busy | 2.4 |
