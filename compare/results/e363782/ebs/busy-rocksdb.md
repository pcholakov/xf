RocksDB, all phases: [("flushed bytes", 1113778334), ("compaction read bytes", 11271232035), ("compaction written bytes", 11636505798), ("write stall microseconds", 0), ("block cache hits", 4755483), ("block cache misses", 763084)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results-after/ebs/busy-rocksdb.csv statistics=results-after/ebs/busy-rocksdb.txt records=400000 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 579.1 | 208.9 | 4849.7 | 9175.0 | 18966.6 |
| begin | 50000 | 0.4 | 0.3 | 1.1 | 3.1 | 20.6 |
| `get` that finds a value | 573967 | 12.6 | 1.4 | 53.2 | 1146.9 | 5162.6 |
| `get` that finds none | 82025 | 47.4 | 19.5 | 1048.6 | 1310.7 | 2844.2 |
| scan of a prefix | 127988 | 108.6 | 28.7 | 1146.9 | 1966.1 | 3443.4 |
| buffer the writes of a record | 400000 | 3.3 | 1.7 | 14.3 | 25.1 | 60.6 |
| commit | 50000 | 51.8 | 48.1 | 112.6 | 176.1 | 1391.8 |

Slowest transactions, in milliseconds, and the second they ended at: 19.0 at 23.0, 16.5 at 22.6, 16.2 at 23.8, 15.5 at 22.8, 15.5 at 22.5, 14.8 at 22.2, 14.7 at 23.2, 14.5 at 22.3, 14.2 at 22.2, 13.7 at 23.4.

| | fill | steady |
|---|---|---|
| seconds | 65.9 | 29.3 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10225 MiB | 1568 MiB |
| written, as Linux sent to the disk | 10229 MiB | 1568 MiB |
| read from the disk | 2071 MiB | 1243 MiB |
| CPU seconds, all threads | 114.8 | 26.8 |
| slowest transaction, milliseconds | 23.0 | 19.0 |

| steady | |
|---|---|
| records a second, elapsed | 13654 |
| records a second, in the engine | 13813 |
| bytes in a record | 912 |
| seconds to settle afterwards | 6.6 |
| written for each byte received, settled | 5.57 |
| files at the end | 792 MiB |
| memory at most | 261 MiB |
| calls of merge operators | 2800092 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 108.3 s |
| of that, counted by Linux as waiting for a disk | 23.6 s |
| CPU time, all threads | 148.1 s |
| `nvme1n1`: read, written | 4004, 12205 MiB |
| speed, both ways | 157 MB/s |
| requests | 942 a second, 163 KiB each |
| busy | 55% of the time |
| queue depth while busy | 3.4 |
