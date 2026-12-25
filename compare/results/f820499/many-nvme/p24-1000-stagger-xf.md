xf /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-1000-stagger-xf.csv stagger=140000 helper=1 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4799944 | 41.1 | 16.4 | 393.2 | 655.4 | 3557.4 |
| begin | 4799944 | 1.3 | 1.0 | 3.7 | 15.6 | 2997.4 |
| `get` that finds a value | 6887694 | 5.6 | 2.0 | 41.0 | 143.4 | 1936.3 |
| `get` that finds none | 984441 | 3.9 | 3.0 | 26.1 | 48.1 | 723.6 |
| scan of a prefix | 1536140 | 45.5 | 18.4 | 294.9 | 499.7 | 1443.1 |
| buffer the writes of a record | 4800000 | 1.5 | 0.8 | 6.5 | 15.6 | 780.8 |
| commit | 4799944 | 14.9 | 10.8 | 57.3 | 204.8 | 3554.6 |
| in it, `apply` of a record | 4799859 | 14.3 | 10.0 | 55.3 | 192.5 | 3553.6 |
| in it, `apply` that ends a cycle | 141 | 280.9 | 270.3 | 499.7 | 563.6 | 563.6 |
| record, from arrival to commit | 4800000 | 100.2 | 75.8 | 450.6 | 720.9 | 3676.8 |

Slowest transactions, in milliseconds, and the second they ended at: 3.3 at 113.4, 2.0 at 22.5, 2.0 at 0.0, 1.9 at 1.4, 1.8 at 16.3, 1.8 at 141.8, 1.7 at 27.4, 1.7 at 1.7, 1.7 at 0.2, 1.7 at 3.8.

| | fill | steady |
|---|---|---|
| seconds | 299.5 | 200.0 |
| received, keys and values | 96758 MiB | 4175 MiB |
| written, as the program asked | 328213 MiB | 17822 MiB |
| written, as Linux sent to the disk | 328838 MiB | 17856 MiB |
| read from the disk | 8014 MiB | 5532 MiB |
| CPU seconds, all threads | 4725.6 | 335.5 |
| slowest transaction, milliseconds | 96.9 | 3.6 |

| steady | |
|---|---|
| records a second, elapsed | 23999 |
| records a second, in the engine | 584146 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.28 |
| files at the end | 6143, 24707 MiB |
| memory at most | 5875 MiB |
| calls of merge operators | 67075621 |
| read | 11880114 found, 984441 missing, digest 7df71ea1fb9a5087 |
| contents | 195642030 pairs, digest 13a44c39b4d394c2 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 560.5 s |
| of that, counted by Linux as waiting for a disk | 11.5 s |
| CPU time, all threads | 5118.6 s |
| `nvme2n1`: read, written | 22200, 354593 MiB |
| speed, both ways | 705 MB/s |
| requests | 7007 a second, 98 KiB each |
| busy | 25% of the time |
| queue depth while busy | 6.9 |
