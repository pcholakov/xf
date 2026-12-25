RocksDB, all phases: [("flushed bytes", 25403690901), ("compaction read bytes", 168869026128), ("compaction written bytes", 170992515375), ("write stall microseconds", 5221801612), ("block cache hits", 96253843), ("block cache misses", 10925579)]
rocksdb /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=results/ebs/p24-paced-rocksdb-split1.csv split=1 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4797906 | 46.2 | 17.9 | 368.6 | 507.9 | 4053.2 |
| begin | 4797906 | 0.7 | 0.5 | 2.8 | 7.2 | 859.8 |
| `get` that finds a value | 6887118 | 7.5 | 3.3 | 54.3 | 79.9 | 3420.1 |
| `get` that finds none | 984845 | 23.7 | 26.1 | 69.6 | 143.4 | 1422.8 |
| scan of a prefix | 1536172 | 43.8 | 37.9 | 124.9 | 196.6 | 3501.5 |
| buffer the writes of a record | 4800000 | 3.3 | 2.1 | 11.8 | 23.0 | 972.5 |
| commit | 4797906 | 12.5 | 8.2 | 42.0 | 53.2 | 2110.2 |
| record, from arrival to commit | 4800000 | 106.6 | 75.8 | 442.4 | 770.0 | 6866.4 |

Slowest transactions, in milliseconds, and the second they ended at: 1.5 at 105.8, 1.5 at 117.5, 1.5 at 194.0, 1.5 at 141.1, 1.4 at 158.8, 1.4 at 189.1, 1.4 at 199.5, 1.4 at 149.9, 1.4 at 88.2, 1.3 at 52.9.

| | fill | steady |
|---|---|---|
| seconds | 350.4 | 200.0 |
| received, keys and values | 95359 MiB | 4175 MiB |
| written, as the program asked | 164046 MiB | 17752 MiB |
| written, as Linux sent to the disk | 164088 MiB | 17757 MiB |
| read from the disk | 2574 MiB | 999 MiB |
| CPU seconds, all threads | 2998.1 | 416.0 |
| slowest transaction, milliseconds | 1782.0 | 4.1 |

| steady | |
|---|---|
| records a second, elapsed | 23999 |
| records a second, in the engine | 519416 |
| bytes in a record | 912 |
| seconds to settle afterwards | 45.5 |
| CPU seconds to settle | 38.6 |
| written for each byte received, settled | 5.58 |
| files at the end | 533, 19149 MiB |
| memory at most | 3184 MiB |
| calls of merge operators | 63767690 |
| read | 11879474 found, 984845 missing, digest 477e25263ae31a9b |
| contents | 195618107 pairs, digest 32e68a31aa07dbb6 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 679.4 s |
| of that, counted by Linux as waiting for a disk | 137.7 s |
| CPU time, all threads | 3515.1 s |
| `nvme1n1`: read, written | 6242, 188564 MiB |
| speed, both ways | 301 MB/s |
| requests | 1254 a second, 234 KiB each |
| busy | 51% of the time |
| queue depth while busy | 15.6 |
