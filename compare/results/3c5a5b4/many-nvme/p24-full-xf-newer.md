xf /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-full-xf-newer.csv helper=1 batch=2 records=2000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 24000000 | 233.1 | 36.9 | 4194.3 | 8257.5 | 33466.2 |
| begin | 24000000 | 1.0 | 0.6 | 1.4 | 9.2 | 17972.9 |
| `get` that finds a value | 68941437 | 12.5 | 1.8 | 49.2 | 2752.5 | 18759.0 |
| `get` that finds none | 9778677 | 6.2 | 2.8 | 29.2 | 901.1 | 13110.1 |
| scan of a prefix | 15360184 | 149.8 | 23.6 | 3276.8 | 5898.2 | 31696.8 |
| buffer the writes of a record | 48000000 | 2.1 | 0.8 | 7.6 | 19.5 | 13378.5 |
| commit | 24000000 | 93.6 | 26.1 | 2490.4 | 7733.2 | 33265.2 |
| in it, `apply` of a record | 47998584 | 46.1 | 9.0 | 720.9 | 6291.5 | 33244.0 |
| in it, `apply` that ends a cycle | 1416 | 499.2 | 352.3 | 3342.3 | 5767.2 | 6687.9 |

Slowest transactions, in milliseconds, and the second they ended at: 32.7 at 58.6, 26.6 at 115.3, 20.6 at 62.8, 20.6 at 202.2, 20.3 at 94.2, 20.2 at 2.5, 20.0 at 68.2, 19.2 at 202.2, 19.0 at 104.8, 18.3 at 94.8.

| | fill | steady |
|---|---|---|
| seconds | 293.6 | 238.6 |
| received, keys and values | 95359 MiB | 41752 MiB |
| written, as the program asked | 323257 MiB | 176961 MiB |
| written, as Linux sent to the disk | 323872 MiB | 177299 MiB |
| read from the disk | 5820 MiB | 59037 MiB |
| CPU seconds, all threads | 4641.8 | 3778.4 |
| slowest transaction, milliseconds | 86.0 | 33.5 |

| steady | |
|---|---|
| records a second, elapsed | 201214 |
| records a second, in the engine | 205929 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.25 |
| files at the end | 6748, 26978 MiB |
| memory at most | 6361 MiB |
| calls of merge operators | 97048950 |
| read | 118861825 found, 9778677 missing, digest f1689dfef207fc59 |
| contents | 196079605 pairs, digest 30c9c9a2e6c811a5 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 599.2 s |
| of that, counted by Linux as waiting for a disk | 25.5 s |
| CPU time, all threads | 8483.9 s |
| `nvme2n1`: read, written | 75178, 512966 MiB |
| speed, both ways | 1029 MB/s |
| requests | 12775 a second, 79 KiB each |
| busy | 43% of the time |
| queue depth while busy | 6.3 |
