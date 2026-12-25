xf /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-paced-xf-alone.csv helper=0 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4795648 | 79.5 | 27.6 | 573.4 | 1638.4 | 6378.8 |
| begin | 4795648 | 1.6 | 1.4 | 5.0 | 20.5 | 1925.1 |
| `get` that finds a value | 6887118 | 6.7 | 2.6 | 51.2 | 155.6 | 1558.1 |
| `get` that finds none | 984845 | 4.2 | 3.4 | 27.1 | 54.3 | 722.1 |
| scan of a prefix | 1536172 | 51.0 | 22.5 | 319.5 | 540.7 | 1364.5 |
| buffer the writes of a record | 4800000 | 1.5 | 0.8 | 6.4 | 17.9 | 1209.6 |
| commit | 4795648 | 49.6 | 18.4 | 368.6 | 1572.9 | 6363.9 |
| in it, `apply` of a record | 4799856 | 48.5 | 17.4 | 368.6 | 1540.1 | 6362.0 |
| in it, `apply` that ends a cycle | 144 | 881.0 | 704.5 | 2228.2 | 2367.8 | 2367.8 |
| in it, `publish` | 144 | 2148.0 | 2064.4 | 4038.8 | 4038.8 | 4038.8 |
| record, from arrival to commit | 4800000 | 141.5 | 86.0 | 688.1 | 2097.2 | 7369.6 |

Slowest transactions, in milliseconds, and the second they ended at: 4.6 at 74.2, 4.6 at 172.3, 4.6 at 103.1, 4.4 at 172.6, 4.4 at 104.1, 4.4 at 176.2, 4.4 at 198.4, 4.3 at 171.6, 4.2 at 29.1, 4.2 at 171.9.

| | fill | steady |
|---|---|---|
| seconds | 310.1 | 200.0 |
| received, keys and values | 95359 MiB | 4175 MiB |
| written, as the program asked | 322107 MiB | 16853 MiB |
| written, as Linux sent to the disk | 322720 MiB | 16885 MiB |
| read from the disk | 5275 MiB | 5929 MiB |
| CPU seconds, all threads | 4905.0 | 386.8 |
| slowest transaction, milliseconds | 124.7 | 6.4 |

| steady | |
|---|---|
| records a second, elapsed | 23999 |
| records a second, in the engine | 302037 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.04 |
| files at the end | 5423, 21833 MiB |
| memory at most | 6060 MiB |
| calls of merge operators | 65868489 |
| read | 11879474 found, 984845 missing, digest 477e25263ae31a9b |
| contents | 195618107 pairs, digest 32e68a31aa07dbb6 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 612.0 s |
| of that, counted by Linux as waiting for a disk | 16.9 s |
| CPU time, all threads | 5385.0 s |
| `nvme2n1`: read, written | 18619, 347088 MiB |
| speed, both ways | 627 MB/s |
| requests | 6245 a second, 98 KiB each |
| busy | 19% of the time |
| queue depth while busy | 8.0 |
