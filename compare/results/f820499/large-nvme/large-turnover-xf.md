xf /mnt/nvme/xf-v4/store retained=2000000 timeline=results/nvme/large-turnover-xf.csv helper=1 batch=2 records=25000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12500000 | 286.9 | 28.2 | 2883.6 | 4456.4 | 10032.9 |
| begin | 12500000 | 0.5 | 0.4 | 1.5 | 12.8 | 1457.1 |
| `get` that finds a value | 35999996 | 26.4 | 1.4 | 385.0 | 557.1 | 2006.7 |
| `get` that finds none | 4999993 | 7.4 | 3.3 | 143.4 | 409.6 | 1070.7 |
| scan of a prefix | 8000004 | 282.0 | 196.6 | 1343.5 | 1736.7 | 3785.8 |
| buffer the writes of a record | 25000000 | 1.4 | 0.7 | 7.2 | 16.4 | 700.6 |
| commit | 12500000 | 23.9 | 19.5 | 90.1 | 249.9 | 6091.3 |
| in it, `apply` of a record | 24999262 | 11.4 | 6.9 | 51.2 | 104.4 | 5397.8 |
| in it, `apply` that ends a cycle | 738 | 2018.5 | 1998.8 | 2883.6 | 3275.8 | 3275.8 |

Slowest transactions, in milliseconds, and the second they ended at: 10.0 at 2955.1, 9.6 at 1135.8, 9.5 at 620.3, 9.3 at 2758.4, 9.0 at 1796.5, 9.0 at 2426.4, 9.0 at 2563.8, 8.9 at 2549.6, 8.9 at 1781.6, 8.8 at 653.8.

| | fill | steady |
|---|---|---|
| seconds | 1722.9 | 3614.8 |
| received, keys and values | 39727 MiB | 21746 MiB |
| written, as the program asked | 197779 MiB | 121510 MiB |
| written, as Linux sent to the disk | 198146 MiB | 121739 MiB |
| read from the disk | 70648 MiB | 332183 MiB |
| CPU seconds, all threads | 2079.7 | 2398.1 |
| slowest transaction, milliseconds | 72.5 | 10.0 |

| steady | |
|---|---|
| records a second, elapsed | 6916 |
| records a second, in the engine | 6971 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 5.60 |
| files at the end | 2249, 9091 MiB |
| memory at most | 800 MiB |
| calls of merge operators | 44000542 |
| read | 62000002 found, 4999993 missing, digest 642a19acd44dacef |
| contents | 78401583 pairs, digest 3832bb5f3e5af729 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 5365.5 s |
| of that, counted by Linux as waiting for a disk | 967.2 s |
| CPU time, all threads | 4504.9 s |
| `nvme2n1`: read, written | 411791, 326480 MiB |
| speed, both ways | 144 MB/s |
| requests | 4002 a second, 35 KiB each |
| busy | 48% of the time |
| queue depth while busy | 1.3 |
