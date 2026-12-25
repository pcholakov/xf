xf /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-paced-xf-newer.csv helper=1 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4773612 | 43.9 | 15.4 | 434.2 | 901.1 | 33745.1 |
| begin | 4773612 | 1.4 | 1.1 | 2.2 | 12.5 | 7090.2 |
| `get` that finds a value | 6887118 | 5.9 | 2.0 | 47.1 | 147.5 | 8864.2 |
| `get` that finds none | 984845 | 3.7 | 3.1 | 26.1 | 49.2 | 3288.5 |
| scan of a prefix | 1536172 | 49.4 | 20.0 | 294.9 | 704.5 | 6572.5 |
| buffer the writes of a record | 4800000 | 1.4 | 0.7 | 5.9 | 14.1 | 4403.2 |
| commit | 4773612 | 16.0 | 9.7 | 69.6 | 270.3 | 32056.5 |
| in it, `apply` of a record | 4799856 | 15.2 | 9.2 | 67.6 | 327.7 | 13869.3 |
| in it, `apply` that ends a cycle | 144 | 429.3 | 352.3 | 2064.4 | 2381.2 | 2381.2 |
| record, from arrival to commit | 4800000 | 123.9 | 75.8 | 704.5 | 4325.4 | 48991.8 |

Slowest transactions, in milliseconds, and the second they ended at: 9.2 at 0.0, 6.1 at 0.0, 5.8 at 31.0, 5.6 at 133.1, 5.6 at 31.0, 5.5 at 132.3, 5.5 at 98.3, 4.9 at 0.2, 4.9 at 98.8, 4.7 at 99.0.

| | fill | steady |
|---|---|---|
| seconds | 296.1 | 200.0 |
| received, keys and values | 95359 MiB | 4175 MiB |
| written, as the program asked | 323188 MiB | 16567 MiB |
| written, as Linux sent to the disk | 323804 MiB | 16599 MiB |
| read from the disk | 5996 MiB | 5945 MiB |
| CPU seconds, all threads | 4693.5 | 368.7 |
| slowest transaction, milliseconds | 99.1 | 33.7 |

| steady | |
|---|---|
| records a second, elapsed | 23999 |
| records a second, in the engine | 550026 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 3.98 |
| files at the end | 5994, 24104 MiB |
| memory at most | 6138 MiB |
| calls of merge operators | 65887216 |
| read | 11879474 found, 984845 missing, digest 477e25263ae31a9b |
| contents | 195618107 pairs, digest 32e68a31aa07dbb6 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 558.7 s |
| of that, counted by Linux as waiting for a disk | 10.7 s |
| CPU time, all threads | 5134.9 s |
| `nvme2n1`: read, written | 20849, 349637 MiB |
| speed, both ways | 695 MB/s |
| requests | 6819 a second, 100 KiB each |
| busy | 21% of the time |
| queue depth while busy | 8.0 |
