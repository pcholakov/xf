RocksDB, all phases: [("flushed bytes", 1113799277), ("compaction read bytes", 10765561032), ("compaction written bytes", 11182275596), ("write stall microseconds", 0), ("block cache hits", 4805590), ("block cache misses", 740179)]
rocksdb /mnt/nvme/xf-compare/store retained=200000 timeline=results/nvme/typical-rocksdb.csv statistics=results/nvme/typical-rocksdb.txt records=400000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 76.3 | 21.5 | 655.4 | 1048.6 | 2702.2 |
| begin | 200000 | 0.2 | 0.2 | 0.6 | 1.1 | 83.1 |
| `get` that finds a value | 573967 | 5.1 | 1.3 | 42.0 | 286.7 | 861.2 |
| `get` that finds none | 82025 | 20.7 | 18.4 | 163.8 | 401.4 | 879.2 |
| scan of a prefix | 127988 | 55.5 | 27.6 | 368.6 | 524.3 | 1908.1 |
| buffer the writes of a record | 400000 | 2.6 | 1.4 | 10.8 | 19.5 | 42.8 |
| commit | 200000 | 12.2 | 10.8 | 38.9 | 54.3 | 1236.5 |

Slowest transactions, in milliseconds, and the second they ended at: 2.7 at 0.0, 1.9 at 12.7, 1.9 at 12.2, 1.8 at 0.0, 1.8 at 12.9, 1.7 at 12.3, 1.7 at 10.9, 1.7 at 13.5, 1.6 at 0.0, 1.6 at 12.5.

| | fill | steady |
|---|---|---|
| seconds | 53.3 | 15.6 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 9731 MiB | 1514 MiB |
| written, as Linux sent to the disk | 9734 MiB | 1514 MiB |
| read from the disk | 1792 MiB | 1203 MiB |
| CPU seconds, all threads | 111.0 | 24.2 |
| slowest transaction, milliseconds | 8.9 | 2.7 |

| steady | |
|---|---|
| records a second, elapsed | 25687 |
| records a second, in the engine | 26210 |
| bytes in a record | 912 |
| seconds to settle afterwards | 5.4 |
| written for each byte received, settled | 5.74 |
| files at the end | 800 MiB |
| memory at most | 266 MiB |
| calls of merge operators | 2800103 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 78.8 s |
| of that, counted by Linux as waiting for a disk | 5.3 s |
| CPU time, all threads | 142.6 s |
| `nvme2n1`: read, written | 3770, 11769 MiB |
| speed, both ways | 207 MB/s |
| requests | 2251 a second, 90 KiB each |
| busy | 17% of the time |
| queue depth while busy | 2.4 |
