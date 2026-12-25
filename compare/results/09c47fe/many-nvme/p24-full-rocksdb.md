RocksDB, all phases: [("flushed bytes", 36687431795), ("compaction read bytes", 446379868135), ("compaction written bytes", 459235604533), ("write stall microseconds", 0), ("block cache hits", 202834870), ("block cache misses", 41754257)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=final/nvme/p24-full-rocksdb.csv stagger=140000 batch=2 records=2000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 24000000 | 814.1 | 786.4 | 1212.4 | 1933.3 | 3407.9 | 4980.7 | 10033.7 |
| begin | 24000000 | 1.4 | 1.2 | 2.4 | 2.9 | 18.4 | 22.0 | 3090.0 |
| `get` that finds a value | 68946090 | 10.2 | 3.7 | 33.8 | 69.6 | 401.4 | 704.5 | 5414.2 |
| `get` that finds none | 9774044 | 37.6 | 29.2 | 61.4 | 327.7 | 655.4 | 1114.1 | 7310.5 |
| scan of a prefix | 15360128 | 59.7 | 52.2 | 114.7 | 376.8 | 704.5 | 1245.2 | 7053.5 |
| buffer the writes of a record | 48000000 | 5.3 | 3.8 | 10.5 | 18.9 | 30.2 | 52.2 | 3888.8 |
| commit | 24000000 | 719.2 | 688.1 | 1081.3 | 1736.7 | 3276.8 | 4849.7 | 9534.6 |
| transaction of 128, while filling | 875213 | 18667.8 | 18350.1 | 23068.7 | 29884.4 | 36700.2 | 41943.0 | 51021.8 |

Slowest transactions, in milliseconds, and the second they ended at: 8.7 at 717.9, 7.9 at 700.8, 7.0 at 807.8, 7.0 at 660.6, 6.9 at 147.4, 6.9 at 697.8, 6.9 at 572.8, 6.8 at 301.8, 6.8 at 725.1, 6.6 at 106.7.

| | fill | steady |
|---|---|---|
| seconds | 696.2 | 820.1 |
| received, keys and values | 96758 MiB | 41752 MiB |
| written, as the program asked | 236392 MiB | 225020 MiB |
| written, as Linux sent to the disk | 236469 MiB | 225067 MiB |
| read from the disk | 305 MiB | 64210 MiB |
| CPU seconds, all threads | 4072.6 | 5760.9 |
| slowest transaction, milliseconds | 51.0 | 10.0 |

| steady | |
|---|---|
| records a second, elapsed | 58526 |
| records a second, in the engine | 58959 |
| bytes in a record | 912 |
| seconds to settle afterwards | 78.7 |
| CPU seconds to settle | 103.8 |
| written for each byte received, settled | 5.67 |
| files at the end | 364, 19250 MiB |
| memory at most | 2962 MiB |
| calls of merge operators | 95822200 |
| read | 118866422 found, 9774044 missing, digest ee06efe220224f06 |
| contents | 196091218 pairs, digest 49e93a66b4887256 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 1668.4 s |
| of that, counted by Linux as waiting for a disk | 32.1 s |
| CPU time, all threads | 9999.1 s |
| `nvme2n1`: read, written | 71302, 474817 MiB |
| speed, both ways | 343 MB/s |
| requests | 3302 a second, 102 KiB each |
| busy | 17% of the time |
| queue depth while busy | 4.6 |
