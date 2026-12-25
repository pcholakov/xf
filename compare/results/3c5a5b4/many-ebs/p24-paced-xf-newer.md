xf /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=results/ebs/p24-paced-xf-newer.csv helper=1 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4561156 | 121.6 | 15.4 | 1507.3 | 17301.5 | 108616.0 |
| begin | 4561156 | 1.3 | 1.1 | 2.3 | 13.6 | 5260.7 |
| `get` that finds a value | 6887118 | 15.4 | 2.1 | 47.1 | 835.6 | 27595.9 |
| `get` that finds none | 984845 | 4.5 | 3.1 | 26.1 | 48.1 | 22097.2 |
| scan of a prefix | 1536172 | 229.2 | 21.0 | 3604.5 | 19922.9 | 48260.1 |
| buffer the writes of a record | 4800000 | 1.5 | 0.8 | 6.9 | 16.1 | 2879.2 |
| commit | 4561156 | 17.4 | 9.7 | 77.8 | 671.7 | 15588.3 |
| in it, `apply` of a record | 4799856 | 15.8 | 9.5 | 69.6 | 278.5 | 12855.6 |
| in it, `apply` that ends a cycle | 144 | 324.6 | 327.7 | 557.1 | 570.0 | 570.0 |
| record, from arrival to commit | 4800000 | 1218.4 | 73.7 | 34603.0 | 88080.4 | 184969.4 |

Slowest transactions, in milliseconds, and the second they ended at: 93.0 at 33.1, 74.2 at 64.8, 61.7 at 98.6, 60.0 at 31.9, 59.9 at 30.6, 57.1 at 34.3, 56.6 at 67.3, 56.5 at 33.0, 55.8 at 33.5, 53.4 at 31.0.

| | fill | steady |
|---|---|---|
| seconds | 671.1 | 200.0 |
| received, keys and values | 95359 MiB | 4175 MiB |
| written, as the program asked | 323297 MiB | 16300 MiB |
| written, as Linux sent to the disk | 323913 MiB | 16332 MiB |
| read from the disk | 5742 MiB | 5900 MiB |
| CPU seconds, all threads | 4202.9 | 348.5 |
| slowest transaction, milliseconds | 271.0 | 108.6 |

| steady | |
|---|---|
| records a second, elapsed | 23994 |
| records a second, in the engine | 207663 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 3.91 |
| files at the end | 5994, 24104 MiB |
| memory at most | 6147 MiB |
| calls of merge operators | 65887216 |
| read | 11879474 found, 984845 missing, digest 477e25263ae31a9b |
| contents | 195618107 pairs, digest 32e68a31aa07dbb6 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 975.6 s |
| of that, counted by Linux as waiting for a disk | 465.9 s |
| CPU time, all threads | 4625.7 s |
| `nvme1n1`: read, written | 20545, 348217 MiB |
| speed, both ways | 396 MB/s |
| requests | 2326 a second, 166 KiB each |
| busy | 90% of the time |
| queue depth while busy | 22.1 |
