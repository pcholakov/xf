RocksDB, all phases: [("flushed bytes", 4932239459), ("compaction read bytes", 88771596256), ("compaction written bytes", 89256289693), ("write stall microseconds", 0), ("block cache hits", 27167911), ("block cache misses", 5463511)]
rocksdb /mnt/nvme/xf-v4/store partitions=1 retained=200000 timeline=final/nvme/long-hard-rocksdb.csv random=100 batch=2 records=8000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4000000 | 144.2 | 26.6 | 540.7 | 1245.2 | 1867.8 | 2490.4 | 4164.5 |
| begin | 4000000 | 0.3 | 0.2 | 0.5 | 1.2 | 1.4 | 18.4 | 546.1 |
| `get` that finds a value | 11506971 | 11.1 | 1.7 | 20.5 | 270.3 | 483.3 | 655.4 | 1252.4 |
| `get` that finds none | 1613036 | 53.7 | 18.9 | 200.7 | 450.6 | 606.2 | 819.2 | 1355.8 |
| scan of a prefix | 2560008 | 105.3 | 88.1 | 258.0 | 540.7 | 835.6 | 1081.3 | 2036.4 |
| buffer the writes of a record | 8000000 | 3.3 | 1.8 | 7.0 | 14.8 | 25.1 | 35.8 | 493.9 |
| commit | 4000000 | 16.4 | 13.3 | 32.8 | 54.3 | 71.7 | 376.8 | 2042.2 |
| transaction of 128, while filling | 35944 | 1714.3 | 1507.3 | 2490.4 | 4587.5 | 6684.7 | 9961.5 | 10459.1 |

Slowest transactions, in milliseconds, and the second they ended at: 4.2 at 147.2, 4.0 at 30.1, 4.0 at 147.3, 3.9 at 29.9, 3.8 at 299.7, 3.8 at 480.4, 3.7 at 302.3, 3.7 at 146.8, 3.7 at 109.9, 3.7 at 131.1.

| | fill | steady |
|---|---|---|
| seconds | 72.6 | 586.0 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 18026 MiB | 70252 MiB |
| written, as Linux sent to the disk | 18030 MiB | 70262 MiB |
| read from the disk | 7182 MiB | 115320 MiB |
| CPU seconds, all threads | 148.9 | 820.4 |
| slowest transaction, milliseconds | 10.5 | 4.2 |

| steady | |
|---|---|
| records a second, elapsed | 13651 |
| records a second, in the engine | 13874 |
| bytes in a record | 912 |
| seconds to settle afterwards | 15.5 |
| CPU seconds to settle | 10.5 |
| written for each byte received, settled | 10.32 |
| files at the end | 33, 1493 MiB |
| memory at most | 272 MiB |
| calls of merge operators | 8245103 |
| read | 19826997 found, 1613036 missing, digest cc5fb5db24664927 |
| contents | 8186514 pairs, digest 77fb7136f8f488f6 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 682.8 s |
| of that, counted by Linux as waiting for a disk | 125.4 s |
| CPU time, all threads | 983.8 s |
| `nvme2n1`: read, written | 125469, 90004 MiB |
| speed, both ways | 331 MB/s |
| requests | 4061 a second, 80 KiB each |
| busy | 57% of the time |
| queue depth while busy | 1.6 |
