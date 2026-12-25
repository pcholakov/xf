RocksDB, all phases: [("flushed bytes", 4932303287), ("compaction read bytes", 125416342413), ("compaction written bytes", 127058510714), ("write stall microseconds", 0), ("block cache hits", 24720597), ("block cache misses", 6016448)]
rocksdb /mnt/ebs/xf-v4/store partitions=1 retained=200000 timeline=final/ebs/long-hard-rocksdb.csv random=100 batch=2 records=8000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4000000 | 387.1 | 28.2 | 1376.3 | 4128.8 | 6422.5 | 8912.9 | 16775.9 |
| begin | 4000000 | 0.4 | 0.2 | 0.8 | 1.3 | 1.8 | 21.0 | 280.4 |
| `get` that finds a value | 11506971 | 29.6 | 1.8 | 20.5 | 1015.8 | 1474.6 | 2949.1 | 13101.2 |
| `get` that finds none | 1613036 | 155.7 | 18.9 | 901.1 | 1310.7 | 2424.8 | 4325.4 | 14846.3 |
| scan of a prefix | 2560008 | 333.0 | 92.2 | 1081.3 | 1900.5 | 3342.3 | 4849.7 | 9720.0 |
| buffer the writes of a record | 8000000 | 3.5 | 1.8 | 8.4 | 15.4 | 29.2 | 36.9 | 219.3 |
| commit | 4000000 | 18.5 | 14.1 | 39.9 | 60.4 | 79.9 | 1179.6 | 1621.4 |
| transaction of 128, while filling | 35944 | 2186.3 | 1507.3 | 4128.8 | 12320.8 | 18874.4 | 28311.6 | 31180.9 |

Slowest transactions, in milliseconds, and the second they ended at: 16.8 at 892.9, 16.3 at 1180.6, 15.0 at 14.7, 13.9 at 1533.5, 13.5 at 862.1, 13.3 at 1510.6, 13.3 at 534.3, 13.1 at 87.9, 13.0 at 599.8, 13.0 at 836.0.

| | fill | steady |
|---|---|---|
| seconds | 85.6 | 1559.4 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 17394 MiB | 107177 MiB |
| written, as Linux sent to the disk | 17398 MiB | 107191 MiB |
| read from the disk | 6666 MiB | 152075 MiB |
| CPU seconds, all threads | 145.8 | 1131.2 |
| slowest transaction, milliseconds | 31.2 | 16.8 |

| steady | |
|---|---|
| records a second, elapsed | 5130 |
| records a second, in the engine | 5167 |
| bytes in a record | 912 |
| seconds to settle afterwards | 20.4 |
| CPU seconds to settle | 9.2 |
| written for each byte received, settled | 15.59 |
| files at the end | 31, 1486 MiB |
| memory at most | 257 MiB |
| calls of merge operators | 8235283 |
| read | 19826997 found, 1613036 missing, digest cc5fb5db24664927 |
| contents | 8186514 pairs, digest 77fb7136f8f488f6 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 1683.8 s |
| of that, counted by Linux as waiting for a disk | 848.9 s |
| CPU time, all threads | 1290.2 s |
| `nvme1n1`: read, written | 161427, 126094 MiB |
| speed, both ways | 179 MB/s |
| requests | 1559 a second, 112 KiB each |
| busy | 87% of the time |
| queue depth while busy | 2.5 |
