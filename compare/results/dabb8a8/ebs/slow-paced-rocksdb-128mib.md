RocksDB, all phases: [("flushed bytes", 1034470550), ("compaction read bytes", 6822729189), ("compaction written bytes", 7242612059), ("write stall microseconds", 0), ("block cache hits", 3585200), ("block cache misses", 386764)]
rocksdb /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/slow-paced-rocksdb-128mib.csv statistics=results/ebs/slow-paced-rocksdb-128mib.txt records=400000 memory=128 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 99383 | 91.7 | 11.0 | 1703.9 | 2359.3 | 4827.5 |
| begin | 99383 | 0.4 | 0.3 | 1.2 | 4.6 | 786.5 |
| `get` that finds a value | 143465 | 14.0 | 2.0 | 720.9 | 999.4 | 3200.6 |
| `get` that finds none | 20536 | 77.9 | 6.9 | 966.7 | 1310.7 | 2545.3 |
| scan of a prefix | 32020 | 134.6 | 27.6 | 1032.2 | 1802.2 | 2582.1 |
| buffer the writes of a record | 100000 | 2.6 | 1.4 | 11.8 | 14.1 | 32.8 |
| commit | 99383 | 9.0 | 5.0 | 38.9 | 48.1 | 1518.2 |
| record, from arrival to commit | 100000 | 165.8 | 67.6 | 1900.5 | 2949.1 | 8628.7 |

Slowest transactions, in milliseconds, and the second they ended at: 4.8 at 0.5, 4.5 at 0.5, 4.5 at 0.5, 4.4 at 34.4, 3.8 at 18.1, 3.8 at 54.8, 3.7 at 12.3, 3.6 at 1.0, 3.6 at 25.4, 3.6 at 21.3.

| | fill | steady |
|---|---|---|
| seconds | 56.3 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 7837 MiB | 58 MiB |
| written, as Linux sent to the disk | 7839 MiB | 58 MiB |
| read from the disk | 1759 MiB | 219 MiB |
| CPU seconds, all threads | 95.9 | 4.6 |
| slowest transaction, milliseconds | 17.8 | 4.8 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 10979 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 0.67 |
| files at the end | 807 MiB |
| memory at most | 310 MiB |
| calls of merge operators | 2585604 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 161.6 s |
| of that, counted by Linux as waiting for a disk | 14.2 s |
| CPU time, all threads | 103.2 s |
| `nvme1n1`: read, written | 2259, 7923 MiB |
| speed, both ways | 66 MB/s |
| requests | 403 a second, 160 KiB each |
| busy | 24% of the time |
| queue depth while busy | 3.4 |
