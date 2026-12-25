xf /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=final/ebs/p24-full-xf.csv helper=1 stagger=140000 batch=2 records=1000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 12000000 | 420.5 | 34.8 | 278.5 | 11010.0 | 28835.8 | 58720.3 | 117929.2 |
| begin | 12000000 | 0.9 | 0.5 | 0.8 | 1.6 | 16.9 | 999.4 | 6783.8 |
| `get` that finds a value | 34455675 | 22.0 | 1.7 | 20.0 | 42.0 | 5374.0 | 16777.2 | 35489.7 |
| `get` that finds none | 4904391 | 8.2 | 2.6 | 4.0 | 26.6 | 819.2 | 11796.5 | 28737.2 |
| scan of a prefix | 7680032 | 405.3 | 23.0 | 106.5 | 11272.2 | 22020.1 | 33030.1 | 58603.7 |
| buffer the writes of a record | 24000000 | 1.6 | 0.8 | 3.3 | 7.6 | 18.9 | 31.2 | 6597.8 |
| commit | 12000000 | 90.5 | 23.6 | 55.3 | 540.7 | 17301.5 | 57671.7 | 117656.5 |
| in it, `apply` of a record | 23999292 | 44.6 | 8.7 | 29.2 | 86.0 | 6946.8 | 50331.6 | 117605.6 |
| in it, `apply` that ends a cycle | 708 | 335.9 | 294.9 | 368.6 | 1703.9 | 3659.3 | 3659.3 | 3659.3 |
| transaction of 128, while filling | 875213 | 18535.2 | 2883.6 | 75497.5 | 132120.6 | 176160.8 | 222298.1 | 471475.3 |

Slowest transactions, in milliseconds, and the second they ended at: 99.4 at 165.9, 88.7 at 3.8, 84.3 at 64.7, 81.6 at 157.8, 73.4 at 72.3, 73.2 at 137.0, 72.3 at 156.8, 70.8 at 170.4, 70.7 at 31.4, 70.6 at 92.7.

| | fill | steady |
|---|---|---|
| seconds | 687.2 | 262.8 |
| received, keys and values | 96758 MiB | 20876 MiB |
| written, as the program asked | 328323 MiB | 88340 MiB |
| written, as Linux sent to the disk | 328948 MiB | 88508 MiB |
| read from the disk | 7741 MiB | 24512 MiB |
| CPU seconds, all threads | 4234.8 | 1726.8 |
| slowest transaction, milliseconds | 471.5 | 117.9 |

| steady | |
|---|---|
| records a second, elapsed | 91341 |
| records a second, in the engine | 114151 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.24 |
| files at the end | 6653, 26595 MiB |
| memory at most | 6156 MiB |
| calls of merge operators | 80880251 |
| read | 59415751 found, 4904391 missing, digest 06c871a706b1792c |
| contents | 195882681 pairs, digest 964f7e81cbab748e |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 1065.4 s |
| of that, counted by Linux as waiting for a disk | 616.0 s |
| CPU time, all threads | 6039.7 s |
| `nvme1n1`: read, written | 40168, 425576 MiB |
| speed, both ways | 458 MB/s |
| requests | 3354 a second, 133 KiB each |
| busy | 93% of the time |
| queue depth while busy | 27.0 |
