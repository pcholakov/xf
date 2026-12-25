RocksDB, all phases: [("flushed bytes", 12060150437), ("compaction read bytes", 109249073249), ("compaction written bytes", 108300335839), ("write stall microseconds", 100933961), ("block cache hits", 64592146), ("block cache misses", 12472107)]
rocksdb /mnt/nvme/xf-v4/store partitions=8 retained=200000 timeline=results/nvme/p8-full-rocksdb-split1.csv split=1 batch=2 records=2000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 8000000 | 111.8 | 33.8 | 835.6 | 1736.7 | 6417.9 |
| begin | 8000000 | 0.3 | 0.2 | 0.8 | 1.4 | 1916.0 |
| `get` that finds a value | 22980792 | 7.5 | 2.1 | 62.5 | 196.6 | 4793.6 |
| `get` that finds none | 3259249 | 29.3 | 27.1 | 176.1 | 655.4 | 4604.6 |
| scan of a prefix | 5120060 | 77.9 | 52.2 | 417.8 | 1212.4 | 5940.7 |
| buffer the writes of a record | 16000000 | 4.2 | 2.4 | 17.9 | 27.6 | 3243.2 |
| commit | 8000000 | 19.8 | 16.9 | 58.4 | 77.8 | 5589.8 |

Slowest transactions, in milliseconds, and the second they ended at: 6.0 at 35.0, 5.4 at 82.1, 5.3 at 5.2, 4.8 at 11.9, 4.7 at 86.9, 4.6 at 22.2, 4.5 at 15.6, 4.5 at 76.0, 4.4 at 9.7, 4.4 at 35.7.

| | fill | steady |
|---|---|---|
| seconds | 108.0 | 117.2 |
| received, keys and values | 31786 MiB | 13917 MiB |
| written, as the program asked | 48889 MiB | 61422 MiB |
| written, as Linux sent to the disk | 48907 MiB | 61434 MiB |
| read from the disk | 4263 MiB | 48844 MiB |
| CPU seconds, all threads | 999.9 | 1626.9 |
| slowest transaction, milliseconds | 424.6 | 6.4 |

| steady | |
|---|---|
| records a second, elapsed | 136566 |
| records a second, in the engine | 143114 |
| bytes in a record | 912 |
| seconds to settle afterwards | 11.3 |
| CPU seconds to settle | 44.2 |
| written for each byte received, settled | 4.74 |
| files at the end | 171, 6397 MiB |
| memory at most | 1446 MiB |
| calls of merge operators | 31557606 |
| read | 39620910 found, 3259249 missing, digest b23aef7ecdd129d6 |
| contents | 65358898 pairs, digest caf940c6e3379c8c |

| | |
|---|---|
| memory limit, and most used | 8G, 8192 MiB |
| time | 263.2 s |
| of that, counted by Linux as waiting for a disk | 16.5 s |
| CPU time, all threads | 2692.0 s |
| `nvme2n1`: read, written | 57968, 115338 MiB |
| speed, both ways | 690 MB/s |
| requests | 8888 a second, 76 KiB each |
| busy | 43% of the time |
| queue depth while busy | 3.8 |
