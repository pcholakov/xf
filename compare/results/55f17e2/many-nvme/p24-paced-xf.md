xf /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-paced-xf.csv helper=1 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4772588 | 46.6 | 17.9 | 450.6 | 983.0 | 41517.2 |
| begin | 4772588 | 1.9 | 1.4 | 4.2 | 12.8 | 7668.4 |
| `get` that finds a value | 6887118 | 6.2 | 2.4 | 45.1 | 151.6 | 8451.6 |
| `get` that finds none | 984845 | 3.9 | 3.2 | 25.6 | 47.1 | 6105.9 |
| scan of a prefix | 1536172 | 51.1 | 20.5 | 311.3 | 770.0 | 10647.1 |
| buffer the writes of a record | 4800000 | 1.4 | 0.7 | 5.8 | 9.7 | 2798.3 |
| commit | 4772588 | 17.1 | 11.3 | 71.7 | 303.1 | 40709.3 |
| in it, `apply` of a record | 4799856 | 16.1 | 10.5 | 67.6 | 352.3 | 15213.1 |
| in it, `apply` that ends a cycle | 144 | 363.9 | 327.7 | 933.9 | 3611.1 | 3611.1 |
| record, from arrival to commit | 4800000 | 125.8 | 75.8 | 753.7 | 4456.4 | 78245.3 |

Slowest transactions, in milliseconds, and the second they ended at: 6.4 at 166.4, 5.4 at 0.2, 5.2 at 197.3, 5.1 at 166.8, 4.6 at 64.0, 4.6 at 27.9, 4.3 at 95.7, 4.3 at 129.6, 4.1 at 98.5, 3.9 at 0.0.

| | fill | steady |
|---|---|---|
| seconds | 305.7 | 200.0 |
| received, keys and values | 95359 MiB | 4175 MiB |
| written, as the program asked | 323156 MiB | 16627 MiB |
| written, as Linux sent to the disk | 323771 MiB | 16660 MiB |
| read from the disk | 5906 MiB | 5869 MiB |
| CPU seconds, all threads | 4844.1 | 381.3 |
| slowest transaction, milliseconds | 79.0 | 41.5 |

| steady | |
|---|---|
| records a second, elapsed | 23998 |
| records a second, in the engine | 517870 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 3.99 |
| files at the end | 5994, 24104 MiB |
| memory at most | 6139 MiB |
| calls of merge operators | 65887216 |
| read | 11879474 found, 984845 missing, digest 477e25263ae31a9b |
| contents | 195618107 pairs, digest 32e68a31aa07dbb6 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 609.4 s |
| of that, counted by Linux as waiting for a disk | 16.3 s |
| CPU time, all threads | 5333.3 s |
| `nvme2n1`: read, written | 20246, 349637 MiB |
| speed, both ways | 636 MB/s |
| requests | 6365 a second, 98 KiB each |
| busy | 19% of the time |
| queue depth while busy | 8.2 |
