xf /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-full-xf.csv helper=1 batch=2 records=2000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 24000000 | 245.5 | 43.0 | 4194.3 | 8126.5 | 32345.8 |
| begin | 24000000 | 1.5 | 0.9 | 1.9 | 16.1 | 22352.9 |
| `get` that finds a value | 68941437 | 14.1 | 2.2 | 54.3 | 2883.6 | 21972.8 |
| `get` that finds none | 9778677 | 7.1 | 3.1 | 31.2 | 1146.9 | 15024.2 |
| scan of a prefix | 15360184 | 160.1 | 25.6 | 3276.8 | 5898.2 | 32035.8 |
| buffer the writes of a record | 48000000 | 2.1 | 0.8 | 7.7 | 19.5 | 13020.4 |
| commit | 24000000 | 93.9 | 30.2 | 2359.3 | 7340.0 | 29356.2 |
| in it, `apply` of a record | 47998584 | 45.9 | 10.5 | 573.4 | 6029.3 | 29345.6 |
| in it, `apply` that ends a cycle | 1416 | 381.8 | 311.3 | 2555.9 | 3997.7 | 4681.9 |

Slowest transactions, in milliseconds, and the second they ended at: 25.7 at 231.2, 21.8 at 146.9, 20.9 at 235.8, 20.3 at 195.2, 20.2 at 103.7, 19.1 at 99.9, 18.9 at 126.3, 18.5 at 77.5, 18.4 at 3.0, 18.3 at 103.8.

| | fill | steady |
|---|---|---|
| seconds | 308.2 | 251.5 |
| received, keys and values | 95359 MiB | 41752 MiB |
| written, as the program asked | 323275 MiB | 176893 MiB |
| written, as Linux sent to the disk | 323891 MiB | 177231 MiB |
| read from the disk | 5970 MiB | 67584 MiB |
| CPU seconds, all threads | 4885.4 | 3982.3 |
| slowest transaction, milliseconds | 90.3 | 32.3 |

| steady | |
|---|---|
| records a second, elapsed | 190849 |
| records a second, in the engine | 195482 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.24 |
| files at the end | 6748, 26978 MiB |
| memory at most | 6340 MiB |
| calls of merge operators | 97048950 |
| read | 118861825 found, 9778677 missing, digest f1689dfef207fc59 |
| contents | 196079605 pairs, digest 30c9c9a2e6c811a5 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 674.1 s |
| of that, counted by Linux as waiting for a disk | 35.0 s |
| CPU time, all threads | 8970.7 s |
| `nvme2n1`: read, written | 83402, 512856 MiB |
| speed, both ways | 928 MB/s |
| requests | 12048 a second, 75 KiB each |
| busy | 41% of the time |
| queue depth while busy | 6.2 |
