RocksDB, all phases: [("flushed bytes", 10220612860), ("compaction read bytes", 211520403040), ("compaction written bytes", 212950255952), ("write stall microseconds", 0), ("block cache hits", 42122625), ("block cache misses", 12691146)]
rocksdb /mnt/ebs/xf-v4/store retained=2000000 timeline=results/ebs/large-paced-rocksdb.csv batch=32 rate=1000 records=300000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 225748 | 561.9 | 17.4 | 6160.4 | 11534.3 | 29701.2 |
| begin | 225748 | 0.6 | 0.4 | 1.6 | 5.8 | 368.3 |
| `get` that finds a value | 431992 | 93.8 | 2.8 | 1114.1 | 2031.6 | 6475.6 |
| `get` that finds none | 59988 | 348.4 | 38.9 | 1605.6 | 3080.2 | 4995.3 |
| scan of a prefix | 95980 | 629.0 | 835.6 | 1966.1 | 3735.6 | 7825.5 |
| buffer the writes of a record | 300000 | 3.9 | 2.0 | 15.9 | 28.2 | 51.1 |
| commit | 225748 | 16.6 | 7.8 | 90.1 | 159.7 | 1519.0 |
| record, from arrival to commit | 300000 | 1874.7 | 96.3 | 15204.4 | 28311.6 | 49857.7 |

Slowest transactions, in milliseconds, and the second they ended at: 29.7 at 163.7, 26.5 at 175.0, 22.7 at 161.7, 21.8 at 181.6, 21.7 at 174.0, 21.2 at 163.3, 21.2 at 169.2, 20.6 at 161.7, 20.4 at 173.5, 20.4 at 163.7.

| | fill | steady |
|---|---|---|
| seconds | 2655.5 | 300.0 |
| received, keys and values | 39727 MiB | 261 MiB |
| written, as the program asked | 210368 MiB | 2458 MiB |
| written, as Linux sent to the disk | 210413 MiB | 2458 MiB |
| read from the disk | 216063 MiB | 6424 MiB |
| CPU seconds, all threads | 2775.4 | 52.8 |
| slowest transaction, milliseconds | 66.0 | 29.7 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 2365 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.4 |
| CPU seconds to settle | 0.3 |
| written for each byte received, settled | 9.54 |
| files at the end | 139, 7375 MiB |
| memory at most | 315 MiB |
| calls of merge operators | 26116495 |
| read | 743920 found, 59988 missing, digest 8a549b715bccfb8e |
| contents | 78401714 pairs, digest 74fa6346769e3c2e |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 3049.8 s |
| of that, counted by Linux as waiting for a disk | 1099.6 s |
| CPU time, all threads | 2862.1 s |
| `nvme1n1`: read, written | 229433, 213418 MiB |
| speed, both ways | 152 MB/s |
| requests | 1412 a second, 105 KiB each |
| busy | 78% of the time |
| queue depth while busy | 2.4 |
