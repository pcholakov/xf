RocksDB, all phases: [("flushed bytes", 30526990156), ("compaction read bytes", 215377825546), ("compaction written bytes", 214697007452), ("write stall microseconds", 5156748016), ("block cache hits", 154135871), ("block cache misses", 21636495)]
rocksdb /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=cache/rocksdb-split1-24g.csv split=1 stagger=140000 batch=2 records=1000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 12000000 | 217.5 | 34.8 | 385.0 | 4456.4 | 13631.5 | 26738.7 | 84326.8 |
| begin | 12000000 | 0.5 | 0.2 | 0.5 | 0.8 | 1.7 | 18.9 | 19049.6 |
| `get` that finds a value | 34455675 | 17.1 | 2.2 | 31.2 | 60.4 | 3342.3 | 13107.2 | 67234.0 |
| `get` that finds none | 4904391 | 75.9 | 22.0 | 53.2 | 868.4 | 10223.6 | 24117.2 | 71000.8 |
| scan of a prefix | 7680032 | 139.3 | 44.0 | 120.8 | 3145.7 | 11010.0 | 23593.0 | 83963.1 |
| buffer the writes of a record | 24000000 | 6.9 | 2.4 | 8.7 | 17.4 | 32.8 | 6160.4 | 22083.7 |
| commit | 12000000 | 34.1 | 17.9 | 38.9 | 62.5 | 5111.8 | 10223.6 | 35427.3 |
| transaction of 128, while filling | 875213 | 7699.3 | 1671.2 | 2424.8 | 6815.7 | 1543503.9 | 1677721.6 | 1875720.8 |

Slowest transactions, in milliseconds, and the second they ended at: 51.2 at 18.2, 45.5 at 42.9, 45.2 at 49.4, 43.5 at 19.1, 40.7 at 85.5, 38.5 at 68.5, 37.0 at 10.1, 34.5 at 45.9, 33.4 at 7.5, 33.3 at 39.9.

| | fill | steady |
|---|---|---|
| seconds | 356.4 | 134.7 |
| received, keys and values | 96758 MiB | 20876 MiB |
| written, as the program asked | 166879 MiB | 52759 MiB |
| written, as Linux sent to the disk | 166923 MiB | 52775 MiB |
| read from the disk | 2992 MiB | 10979 MiB |
| CPU seconds, all threads | 3036.3 | 1844.0 |
| slowest transaction, milliseconds | 1875.7 | 84.3 |

| steady | |
|---|---|
| records a second, elapsed | 178204 |
| records a second, in the engine | 220661 |
| bytes in a record | 912 |
| seconds to settle afterwards | 39.6 |
| CPU seconds to settle | 135.7 |
| written for each byte received, settled | 3.21 |
| files at the end | 577, 19772 MiB |
| memory at most | 3197 MiB |
| calls of merge operators | 78660397 |
| read | 59415751 found, 4904391 missing, digest 06c871a706b1792c |
| contents | 195882681 pairs, digest 964f7e81cbab748e |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 604.1 s |
| of that, counted by Linux as waiting for a disk | 154.1 s |
| CPU time, all threads | 5077.8 s |
| `nvme1n1`: read, written | 18115, 235532 MiB |
| speed, both ways | 440 MB/s |
| requests | 2101 a second, 205 KiB each |
| busy | 74% of the time |
| queue depth while busy | 14.4 |
