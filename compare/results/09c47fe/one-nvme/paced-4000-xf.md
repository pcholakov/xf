xf /mnt/nvme/xf-v4/store partitions=1 retained=200000 timeline=final/nvme/paced-4000-xf.csv helper=1 batch=32 rate=4000 records=1200000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 1155735 | 44.0 | 11.3 | 54.3 | 639.0 | 1146.9 | 1802.2 | 8851.9 |
| begin | 1155735 | 1.0 | 0.5 | 0.7 | 1.1 | 229.4 | 622.6 | 1274.6 |
| `get` that finds a value | 1722868 | 5.9 | 1.4 | 17.9 | 42.0 | 368.6 | 483.3 | 963.6 |
| `get` that finds none | 245142 | 3.1 | 2.1 | 3.1 | 24.1 | 286.7 | 409.6 | 590.4 |
| scan of a prefix | 384044 | 61.6 | 17.9 | 163.8 | 589.8 | 901.1 | 1179.6 | 1816.2 |
| buffer the writes of a record | 1200000 | 1.3 | 0.7 | 2.8 | 6.7 | 9.2 | 23.6 | 419.5 |
| commit | 1155735 | 11.8 | 7.3 | 23.0 | 52.2 | 124.9 | 884.7 | 3493.0 |
| in it, `apply` of a record | 1199965 | 10.8 | 6.7 | 21.0 | 45.1 | 163.8 | 483.3 | 1955.9 |
| in it, `apply` that ends a cycle | 35 | 249.8 | 241.7 | 303.1 | 345.9 | 345.9 | 345.9 | 345.9 |
| record, from arrival to commit | 1200000 | 123.8 | 69.6 | 249.9 | 933.9 | 1998.8 | 4456.4 | 14037.7 |
| transaction of 128, while filling | 35944 | 3352.3 | 1835.0 | 7340.0 | 12058.6 | 17825.8 | 22020.1 | 23606.8 |

Slowest transactions, in milliseconds, and the second they ended at: 8.9 at 0.5, 5.2 at 0.5, 4.2 at 75.3, 4.0 at 0.1, 3.6 at 7.0, 3.4 at 75.3, 3.1 at 0.1, 3.1 at 0.5, 3.0 at 0.1, 2.9 at 0.2.

| | fill | steady |
|---|---|---|
| seconds | 122.6 | 300.0 |
| received, keys and values | 3973 MiB | 1044 MiB |
| written, as the program asked | 13414 MiB | 4479 MiB |
| written, as Linux sent to the disk | 13440 MiB | 4487 MiB |
| read from the disk | 406 MiB | 1718 MiB |
| CPU seconds, all threads | 152.6 | 80.8 |
| slowest transaction, milliseconds | 23.6 | 8.9 |

| steady | |
|---|---|
| records a second, elapsed | 4000 |
| records a second, in the engine | 23602 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.30 |
| files at the end | 279, 1113 MiB |
| memory at most | 276 MiB |
| calls of merge operators | 3464577 |
| read | 2971004 found, 245142 missing, digest 293e6eda092b55bc |
| contents | 8162587 pairs, digest 95e64c1f460619df |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 426.4 s |
| of that, counted by Linux as waiting for a disk | 9.9 s |
| CPU time, all threads | 237.0 s |
| `nvme2n1`: read, written | 2562, 18258 MiB |
| speed, both ways | 51 MB/s |
| requests | 646 a second, 77 KiB each |
| busy | 5% of the time |
| queue depth while busy | 2.8 |
