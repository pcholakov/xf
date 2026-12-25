RocksDB, all phases: [("flushed bytes", 30746387673), ("compaction read bytes", 334165318703), ("compaction written bytes", 347503251485), ("write stall microseconds", 0), ("block cache hits", 146558609), ("block cache misses", 26947387)]
rocksdb /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=final/ebs/p24-full-rocksdb.csv stagger=140000 batch=2 records=1000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 12000000 | 803.7 | 737.3 | 1212.4 | 2424.8 | 8126.5 | 14942.2 | 57450.0 |
| begin | 12000000 | 1.4 | 1.2 | 2.4 | 2.8 | 18.4 | 21.5 | 3618.8 |
| `get` that finds a value | 34455675 | 12.8 | 3.6 | 32.8 | 67.6 | 917.5 | 6553.6 | 56594.2 |
| `get` that finds none | 4904391 | 56.4 | 27.1 | 60.4 | 802.8 | 5898.2 | 8912.9 | 14857.7 |
| scan of a prefix | 7680032 | 86.8 | 51.2 | 114.7 | 933.9 | 6553.6 | 9961.5 | 36629.5 |
| buffer the writes of a record | 24000000 | 5.2 | 3.6 | 10.2 | 18.9 | 29.7 | 39.9 | 3032.6 |
| commit | 12000000 | 676.6 | 655.4 | 1032.2 | 1671.2 | 3276.8 | 4456.4 | 10304.8 |
| transaction of 128, while filling | 875213 | 18489.1 | 18350.1 | 22544.4 | 28835.8 | 34603.0 | 39845.9 | 48563.6 |

Slowest transactions, in milliseconds, and the second they ended at: 37.8 at 215.3, 25.5 at 252.7, 22.7 at 248.8, 18.9 at 232.2, 18.9 at 231.6, 18.5 at 229.5, 18.0 at 232.7, 17.7 at 248.5, 17.4 at 231.3, 17.3 at 249.0.

| | fill | steady |
|---|---|---|
| seconds | 690.3 | 417.7 |
| received, keys and values | 96758 MiB | 20876 MiB |
| written, as the program asked | 237526 MiB | 115278 MiB |
| written, as Linux sent to the disk | 237603 MiB | 115302 MiB |
| read from the disk | 686 MiB | 30160 MiB |
| CPU seconds, all threads | 4035.5 | 2851.1 |
| slowest transaction, milliseconds | 48.6 | 57.5 |

| steady | |
|---|---|
| records a second, elapsed | 57454 |
| records a second, in the engine | 59724 |
| bytes in a record | 912 |
| seconds to settle afterwards | 80.5 |
| CPU seconds to settle | 61.8 |
| written for each byte received, settled | 5.91 |
| files at the end | 355, 19267 MiB |
| memory at most | 3026 MiB |
| calls of merge operators | 78650627 |
| read | 59415751 found, 4904391 missing, digest 06c871a706b1792c |
| contents | 195882681 pairs, digest 964f7e81cbab748e |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 1274.4 s |
| of that, counted by Linux as waiting for a disk | 108.4 s |
| CPU time, all threads | 7010.1 s |
| `nvme1n1`: read, written | 35844, 362337 MiB |
| speed, both ways | 328 MB/s |
| requests | 1678 a second, 191 KiB each |
| busy | 51% of the time |
| queue depth while busy | 8.9 |
