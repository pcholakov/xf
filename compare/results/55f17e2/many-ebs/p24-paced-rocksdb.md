RocksDB, all phases: [("flushed bytes", 25597266964), ("compaction read bytes", 228048531112), ("compaction written bytes", 241073928518), ("write stall microseconds", 0), ("block cache hits", 96174725), ("block cache misses", 14333716)]
rocksdb /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=results/ebs/p24-paced-rocksdb.csv batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4788559 | 74.0 | 31.2 | 483.3 | 1998.8 | 11876.0 |
| begin | 4788559 | 0.7 | 0.5 | 2.8 | 6.7 | 1225.5 |
| `get` that finds a value | 6887118 | 7.3 | 3.1 | 53.2 | 79.9 | 3358.2 |
| `get` that finds none | 984845 | 23.7 | 26.6 | 69.6 | 155.6 | 4245.2 |
| scan of a prefix | 1536172 | 54.4 | 39.9 | 720.9 | 983.0 | 4660.4 |
| buffer the writes of a record | 4800000 | 3.4 | 2.2 | 12.0 | 18.9 | 1055.5 |
| commit | 4788559 | 37.1 | 18.9 | 217.1 | 1867.8 | 10765.8 |
| record, from arrival to commit | 4800000 | 139.5 | 86.0 | 770.0 | 4456.4 | 19133.6 |

Slowest transactions, in milliseconds, and the second they ended at: 8.8 at 176.4, 8.1 at 176.4, 7.7 at 17.6, 6.7 at 70.6, 6.4 at 70.6, 6.4 at 52.9, 6.3 at 105.9, 6.2 at 17.6, 6.0 at 167.5, 5.8 at 17.7.

| | fill | steady |
|---|---|---|
| seconds | 678.4 | 200.0 |
| received, keys and values | 95359 MiB | 4175 MiB |
| written, as the program asked | 235960 MiB | 18309 MiB |
| written, as Linux sent to the disk | 236036 MiB | 18313 MiB |
| read from the disk | 0 MiB | 1125 MiB |
| CPU seconds, all threads | 3940.8 | 491.1 |
| slowest transaction, milliseconds | 46.1 | 11.9 |

| steady | |
|---|---|
| records a second, elapsed | 23999 |
| records a second, in the engine | 325244 |
| bytes in a record | 912 |
| seconds to settle afterwards | 1.2 |
| CPU seconds to settle | 0.8 |
| written for each byte received, settled | 4.41 |
| files at the end | 378, 19528 MiB |
| memory at most | 3040 MiB |
| calls of merge operators | 63767690 |
| read | 11879474 found, 984845 missing, digest 477e25263ae31a9b |
| contents | 195618107 pairs, digest 32e68a31aa07dbb6 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 975.9 s |
| of that, counted by Linux as waiting for a disk | 49.5 s |
| CPU time, all threads | 4497.0 s |
| `nvme1n1`: read, written | 4642, 255580 MiB |
| speed, both ways | 280 MB/s |
| requests | 1191 a second, 229 KiB each |
| busy | 39% of the time |
| queue depth while busy | 9.2 |
