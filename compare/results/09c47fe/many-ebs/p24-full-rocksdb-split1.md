RocksDB, all phases: [("flushed bytes", 30537322270), ("compaction read bytes", 211157769152), ("compaction written bytes", 210775193912), ("write stall microseconds", 4710647171), ("block cache hits", 155675230), ("block cache misses", 21131307)]
rocksdb /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=final/ebs/p24-full-rocksdb-split1.csv split=1 stagger=140000 batch=2 records=1000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 12000000 | 227.7 | 34.8 | 368.6 | 5374.0 | 13631.5 | 26214.4 | 66175.2 |
| begin | 12000000 | 0.5 | 0.2 | 0.5 | 0.8 | 1.6 | 18.4 | 18942.6 |
| `get` that finds a value | 34455675 | 17.3 | 2.2 | 30.2 | 60.4 | 3735.6 | 13107.2 | 65662.8 |
| `get` that finds none | 4904391 | 77.7 | 12.3 | 54.3 | 1032.2 | 10223.6 | 23068.7 | 56739.8 |
| scan of a prefix | 7680032 | 155.2 | 43.0 | 122.9 | 4063.2 | 11010.0 | 22544.4 | 53274.2 |
| buffer the writes of a record | 24000000 | 6.7 | 2.4 | 8.7 | 17.4 | 32.3 | 6160.4 | 25473.4 |
| commit | 12000000 | 33.2 | 17.4 | 38.9 | 63.5 | 4849.7 | 10223.6 | 55509.7 |
| transaction of 128, while filling | 875213 | 7536.3 | 1802.2 | 2752.5 | 12058.6 | 1543503.9 | 1644167.2 | 1808440.8 |

Slowest transactions, in milliseconds, and the second they ended at: 49.2 at 91.2, 46.0 at 45.5, 44.2 at 27.3, 43.3 at 50.8, 42.1 at 16.5, 40.5 at 5.8, 39.2 at 15.0, 38.2 at 60.6, 37.6 at 68.2, 35.8 at 87.6.

| | fill | steady |
|---|---|---|
| seconds | 344.8 | 146.8 |
| received, keys and values | 96758 MiB | 20876 MiB |
| written, as the program asked | 161463 MiB | 57639 MiB |
| written, as Linux sent to the disk | 161506 MiB | 57655 MiB |
| read from the disk | 2115 MiB | 13579 MiB |
| CPU seconds, all threads | 3098.8 | 1871.3 |
| slowest transaction, milliseconds | 1808.4 | 66.2 |

| steady | |
|---|---|
| records a second, elapsed | 163529 |
| records a second, in the engine | 210793 |
| bytes in a record | 912 |
| seconds to settle afterwards | 29.5 |
| CPU seconds to settle | 105.6 |
| written for each byte received, settled | 3.29 |
| files at the end | 586, 19945 MiB |
| memory at most | 3300 MiB |
| calls of merge operators | 78660385 |
| read | 59415751 found, 4904391 missing, digest 06c871a706b1792c |
| contents | 195882681 pairs, digest 964f7e81cbab748e |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 600.5 s |
| of that, counted by Linux as waiting for a disk | 157.1 s |
| CPU time, all threads | 5138.3 s |
| `nvme1n1`: read, written | 20599, 231724 MiB |
| speed, both ways | 441 MB/s |
| requests | 2151 a second, 200 KiB each |
| busy | 73% of the time |
| queue depth while busy | 14.7 |
