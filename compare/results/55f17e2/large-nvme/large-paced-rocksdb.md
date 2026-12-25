RocksDB, all phases: [("flushed bytes", 10220656309), ("compaction read bytes", 206153360934), ("compaction written bytes", 207296546121), ("write stall microseconds", 0), ("block cache hits", 42794333), ("block cache misses", 12493868)]
rocksdb /mnt/nvme/xf-v4/store retained=2000000 timeline=results/nvme/large-paced-rocksdb.csv batch=32 rate=1000 records=300000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 293762 | 174.5 | 15.1 | 2162.7 | 2490.4 | 4158.8 |
| begin | 293762 | 0.6 | 0.4 | 1.9 | 5.6 | 417.2 |
| `get` that finds a value | 431992 | 33.6 | 2.7 | 442.4 | 589.8 | 1211.0 |
| `get` that finds none | 59988 | 134.5 | 46.1 | 524.3 | 786.4 | 1365.0 |
| scan of a prefix | 95980 | 246.7 | 241.7 | 639.0 | 884.7 | 1187.7 |
| buffer the writes of a record | 300000 | 3.6 | 1.8 | 14.1 | 28.2 | 68.7 |
| commit | 293762 | 12.7 | 6.5 | 51.2 | 71.7 | 1580.7 |
| record, from arrival to commit | 300000 | 292.2 | 75.8 | 2293.8 | 3080.2 | 5211.6 |

Slowest transactions, in milliseconds, and the second they ended at: 4.2 at 176.4, 3.6 at 174.1, 3.6 at 85.9, 3.5 at 191.9, 3.4 at 136.3, 3.2 at 97.5, 3.2 at 22.8, 3.2 at 187.5, 3.2 at 161.1, 3.1 at 175.8.

| | fill | steady |
|---|---|---|
| seconds | 1366.1 | 300.0 |
| received, keys and values | 39727 MiB | 261 MiB |
| written, as the program asked | 203678 MiB | 2465 MiB |
| written, as Linux sent to the disk | 203722 MiB | 2465 MiB |
| read from the disk | 219235 MiB | 5956 MiB |
| CPU seconds, all threads | 2579.7 | 51.2 |
| slowest transaction, milliseconds | 27.3 | 4.2 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 5852 |
| bytes in a record | 912 |
| seconds to settle afterwards | 13.7 |
| CPU seconds to settle | 10.3 |
| written for each byte received, settled | 14.52 |
| files at the end | 132, 7354 MiB |
| memory at most | 332 MiB |
| calls of merge operators | 26116495 |
| read | 743920 found, 59988 missing, digest 8a549b715bccfb8e |
| contents | 78401714 pairs, digest 74fa6346769e3c2e |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 1742.8 s |
| of that, counted by Linux as waiting for a disk | 258.0 s |
| CPU time, all threads | 2674.7 s |
| `nvme2n1`: read, written | 233480, 208009 MiB |
| speed, both ways | 266 MB/s |
| requests | 3836 a second, 68 KiB each |
| busy | 51% of the time |
| queue depth while busy | 1.6 |
