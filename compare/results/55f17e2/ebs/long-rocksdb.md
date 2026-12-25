RocksDB, all phases: [("flushed bytes", 2984946132), ("compaction read bytes", 52250688874), ("compaction written bytes", 52750054587), ("write stall microseconds", 0), ("block cache hits", 22552972), ("block cache misses", 5553104)]
rocksdb /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/long-rocksdb.csv statistics=results/ebs/long-rocksdb.txt records=8000000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4000000 | 207.2 | 24.1 | 2228.2 | 3473.4 | 10437.2 |
| begin | 4000000 | 0.3 | 0.2 | 0.9 | 1.2 | 441.4 |
| `get` that finds a value | 11506971 | 14.4 | 1.5 | 704.5 | 1081.3 | 7158.5 |
| `get` that finds none | 1613036 | 81.7 | 21.0 | 1048.6 | 1376.3 | 5139.5 |
| scan of a prefix | 2560008 | 174.3 | 50.2 | 1179.6 | 1966.1 | 6861.1 |
| buffer the writes of a record | 8000000 | 3.0 | 1.6 | 13.6 | 24.6 | 271.3 |
| commit | 4000000 | 15.0 | 11.8 | 51.2 | 69.6 | 1558.3 |

Slowest transactions, in milliseconds, and the second they ended at: 10.4 at 22.7, 10.4 at 274.6, 9.8 at 22.8, 9.6 at 23.7, 9.3 at 774.0, 9.0 at 23.5, 9.0 at 22.4, 8.4 at 22.7, 7.9 at 91.7, 7.9 at 23.4.

| | fill | steady |
|---|---|---|
| seconds | 68.6 | 837.5 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 9674 MiB | 43071 MiB |
| written, as Linux sent to the disk | 9677 MiB | 43079 MiB |
| read from the disk | 2168 MiB | 41044 MiB |
| CPU seconds, all threads | 114.8 | 691.6 |
| slowest transaction, milliseconds | 19.5 | 10.4 |

| steady | |
|---|---|
| records a second, elapsed | 9552 |
| records a second, in the engine | 9652 |
| bytes in a record | 912 |
| seconds to settle afterwards | 6.2 |
| CPU seconds to settle | 4.0 |
| written for each byte received, settled | 6.25 |
| files at the end | 21, 807 MiB |
| memory at most | 272 MiB |
| calls of merge operators | 8235053 |
| read | 19826997 found, 1613036 missing, digest 8cf16ab7b9052145 |
| contents | 8186514 pairs, digest 07a36107ce42a532 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 919.2 s |
| of that, counted by Linux as waiting for a disk | 354.0 s |
| CPU time, all threads | 813.4 s |
| `nvme1n1`: read, written | 43910, 53293 MiB |
| speed, both ways | 111 MB/s |
| requests | 1234 a second, 88 KiB each |
| busy | 69% of the time |
| queue depth while busy | 2.3 |
