RocksDB, all phases: [("flushed bytes", 29021124118), ("compaction read bytes", 227816395156), ("compaction written bytes", 230236659522), ("write stall microseconds", 2156980129), ("block cache hits", 128329910), ("block cache misses", 19716578)]
rocksdb /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-4000-rocksdb-split1.csv split=1 batch=32 rate=4000 records=800000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 14338393 | 92.4 | 21.0 | 1146.9 | 3670.0 | 27352.4 |
| begin | 14338393 | 0.6 | 0.5 | 1.8 | 12.3 | 4272.7 |
| `get` that finds a value | 27558926 | 10.8 | 3.1 | 75.8 | 737.3 | 21474.6 |
| `get` that finds none | 3928977 | 40.8 | 28.2 | 409.6 | 2359.3 | 18094.9 |
| scan of a prefix | 6144128 | 79.7 | 48.1 | 704.5 | 2687.0 | 23531.6 |
| buffer the writes of a record | 19200000 | 5.0 | 2.6 | 19.5 | 163.8 | 14781.8 |
| commit | 14338393 | 19.1 | 9.5 | 124.9 | 639.0 | 22861.7 |
| record, from arrival to commit | 19200000 | 568.0 | 116.7 | 5898.2 | 13631.5 | 35812.6 |

Slowest transactions, in milliseconds, and the second they ended at: 20.4 at 53.5, 18.4 at 194.1, 17.2 at 168.0, 16.6 at 88.2, 15.6 at 49.6, 15.0 at 185.8, 14.6 at 71.3, 14.1 at 75.2, 13.8 at 27.3, 13.6 at 196.3.

| | fill | steady |
|---|---|---|
| seconds | 281.4 | 200.0 |
| received, keys and values | 95359 MiB | 16701 MiB |
| written, as the program asked | 152565 MiB | 90728 MiB |
| written, as Linux sent to the disk | 152612 MiB | 90747 MiB |
| read from the disk | 3867 MiB | 26785 MiB |
| CPU seconds, all threads | 3327.8 | 2304.0 |
| slowest transaction, milliseconds | 1810.9 | 27.4 |

| steady | |
|---|---|
| records a second, elapsed | 95995 |
| records a second, in the engine | 347798 |
| bytes in a record | 912 |
| seconds to settle afterwards | 13.7 |
| CPU seconds to settle | 40.8 |
| written for each byte received, settled | 5.67 |
| files at the end | 533, 19232 MiB |
| memory at most | 3319 MiB |
| calls of merge operators | 74066887 |
| read | 47527146 found, 3928977 missing, digest 4951646f5e24cffe |
| contents | 195811135 pairs, digest b303b7e85c39e92e |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 570.8 s |
| of that, counted by Linux as waiting for a disk | 16.2 s |
| CPU time, all threads | 5735.8 s |
| `nvme2n1`: read, written | 35586, 248624 MiB |
| speed, both ways | 522 MB/s |
| requests | 4946 a second, 103 KiB each |
| busy | 20% of the time |
| queue depth while busy | 5.3 |
