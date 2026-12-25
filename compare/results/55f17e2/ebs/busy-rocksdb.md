RocksDB, all phases: [("flushed bytes", 1113786952), ("compaction read bytes", 11406735046), ("compaction written bytes", 11766693597), ("write stall microseconds", 0), ("block cache hits", 4735298), ("block cache misses", 765461)]
rocksdb /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/busy-rocksdb.csv statistics=results/ebs/busy-rocksdb.txt records=400000 batch=8

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 50000 | 518.1 | 204.8 | 4325.4 | 9175.0 | 18615.6 |
| begin | 50000 | 0.4 | 0.3 | 1.0 | 3.6 | 21.7 |
| `get` that finds a value | 573967 | 10.8 | 1.4 | 50.2 | 1081.3 | 3178.7 |
| `get` that finds none | 82025 | 39.9 | 20.0 | 933.9 | 1212.4 | 2211.6 |
| scan of a prefix | 127988 | 98.1 | 28.2 | 1146.9 | 1802.2 | 2962.6 |
| buffer the writes of a record | 400000 | 3.3 | 1.8 | 14.1 | 24.6 | 62.0 |
| commit | 50000 | 51.4 | 48.1 | 110.6 | 159.7 | 1293.9 |

Slowest transactions, in milliseconds, and the second they ended at: 18.6 at 22.6, 16.3 at 22.7, 16.3 at 23.5, 16.2 at 23.1, 16.0 at 23.5, 15.4 at 22.3, 14.3 at 22.7, 13.9 at 23.2, 13.3 at 22.6, 13.3 at 22.4.

| | fill | steady |
|---|---|---|
| seconds | 68.0 | 26.2 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10342 MiB | 1387 MiB |
| written, as Linux sent to the disk | 10345 MiB | 1387 MiB |
| read from the disk | 2066 MiB | 1000 MiB |
| CPU seconds, all threads | 118.9 | 25.4 |
| slowest transaction, milliseconds | 26.8 | 18.6 |

| steady | |
|---|---|
| records a second, elapsed | 15245 |
| records a second, in the engine | 15441 |
| bytes in a record | 912 |
| seconds to settle afterwards | 10.1 |
| CPU seconds to settle | 5.3 |
| written for each byte received, settled | 5.59 |
| files at the end | 22, 788 MiB |
| memory at most | 259 MiB |
| calls of merge operators | 2800094 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 111.0 s |
| of that, counted by Linux as waiting for a disk | 23.4 s |
| CPU time, all threads | 152.4 s |
| `nvme1n1`: read, written | 3994, 12330 MiB |
| speed, both ways | 154 MB/s |
| requests | 903 a second, 167 KiB each |
| busy | 53% of the time |
| queue depth while busy | 3.4 |
