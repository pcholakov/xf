xf /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=results/ebs/p24-paced-xf.csv helper=1 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4563015 | 123.2 | 17.4 | 1507.3 | 16777.2 | 137654.3 |
| begin | 4563015 | 1.8 | 1.3 | 4.0 | 11.8 | 9948.2 |
| `get` that finds a value | 6887118 | 15.1 | 2.4 | 45.1 | 868.4 | 37637.9 |
| `get` that finds none | 984845 | 4.5 | 3.1 | 25.6 | 47.1 | 23570.9 |
| scan of a prefix | 1536172 | 231.1 | 22.5 | 3932.2 | 19398.7 | 44625.5 |
| buffer the writes of a record | 4800000 | 1.4 | 0.7 | 6.3 | 15.6 | 1348.1 |
| commit | 4563015 | 18.3 | 10.8 | 75.8 | 655.4 | 28963.3 |
| in it, `apply` of a record | 4799856 | 16.5 | 10.2 | 67.6 | 294.9 | 11344.3 |
| in it, `apply` that ends a cycle | 144 | 285.1 | 286.7 | 469.1 | 469.1 | 469.1 |
| record, from arrival to commit | 4800000 | 1332.4 | 75.8 | 35651.6 | 134217.7 | 321742.6 |

Slowest transactions, in milliseconds, and the second they ended at: 119.5 at 0.5, 115.4 at 0.3, 79.7 at 167.3, 78.7 at 33.1, 77.5 at 31.1, 73.1 at 0.4, 64.9 at 31.9, 64.3 at 34.5, 61.5 at 30.6, 59.8 at 30.7.

| | fill | steady |
|---|---|---|
| seconds | 670.8 | 200.0 |
| received, keys and values | 95359 MiB | 4175 MiB |
| written, as the program asked | 323280 MiB | 16311 MiB |
| written, as Linux sent to the disk | 323896 MiB | 16342 MiB |
| read from the disk | 5809 MiB | 5857 MiB |
| CPU seconds, all threads | 4317.4 | 358.9 |
| slowest transaction, milliseconds | 294.9 | 137.7 |

| steady | |
|---|---|
| records a second, elapsed | 23997 |
| records a second, in the engine | 205004 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 3.91 |
| files at the end | 5994, 24104 MiB |
| memory at most | 6141 MiB |
| calls of merge operators | 65887216 |
| read | 11879474 found, 984845 missing, digest 477e25263ae31a9b |
| contents | 195618107 pairs, digest 32e68a31aa07dbb6 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 1031.9 s |
| of that, counted by Linux as waiting for a disk | 481.8 s |
| CPU time, all threads | 4788.4 s |
| `nvme1n1`: read, written | 20168, 348010 MiB |
| speed, both ways | 374 MB/s |
| requests | 2262 a second, 162 KiB each |
| busy | 85% of the time |
| queue depth while busy | 23.7 |
