RocksDB, all phases: [("flushed bytes", 1108050022), ("compaction read bytes", 8928350728), ("compaction written bytes", 9426561655), ("write stall microseconds", 0), ("block cache hits", 4369295), ("block cache misses", 575982)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/typical-rocksdb-128mib.csv statistics=results/nvme/typical-rocksdb-128mib.txt records=400000 memory=128 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 80.4 | 22.0 | 737.3 | 1474.6 | 3007.2 |
| begin | 200000 | 0.2 | 0.2 | 0.7 | 1.1 | 34.7 |
| `get` that finds a value | 573967 | 6.0 | 1.4 | 139.3 | 344.1 | 837.2 |
| `get` that finds none | 82025 | 22.8 | 5.5 | 286.7 | 417.8 | 680.3 |
| scan of a prefix | 127988 | 55.1 | 23.6 | 385.0 | 540.7 | 950.0 |
| buffer the writes of a record | 400000 | 2.6 | 1.5 | 11.0 | 20.0 | 103.9 |
| commit | 200000 | 13.1 | 11.5 | 42.0 | 56.3 | 1773.8 |

Slowest transactions, in milliseconds, and the second they ended at: 3.0 at 12.0, 2.9 at 12.3, 2.9 at 12.0, 2.5 at 12.6, 2.5 at 12.0, 2.4 at 0.1, 2.4 at 16.2, 2.4 at 12.1, 2.3 at 6.8, 2.3 at 12.1.

| | fill | steady |
|---|---|---|
| seconds | 51.8 | 16.4 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 8252 MiB | 1469 MiB |
| written, as Linux sent to the disk | 8254 MiB | 1469 MiB |
| read from the disk | 1498 MiB | 1581 MiB |
| CPU seconds, all threads | 101.6 | 24.1 |
| slowest transaction, milliseconds | 7.5 | 3.0 |

| steady | |
|---|---|
| records a second, elapsed | 24391 |
| records a second, in the engine | 24871 |
| bytes in a record | 912 |
| seconds to settle afterwards | 3.8 |
| written for each byte received, settled | 5.16 |
| files at the end | 804 MiB |
| memory at most | 322 MiB |
| calls of merge operators | 2800092 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 77.8 s |
| of that, counted by Linux as waiting for a disk | 5.3 s |
| CPU time, all threads | 132.1 s |
| `nvme2n1`: read, written | 4102, 10078 MiB |
| speed, both ways | 191 MB/s |
| requests | 2206 a second, 85 KiB each |
| busy | 18% of the time |
| queue depth while busy | 2.2 |
