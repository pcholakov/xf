xf /mnt/ebs/xf-v4/store partitions=1 retained=200000 timeline=final/ebs/long-hard-xf.csv helper=1 random=100 batch=2 records=8000000

| microseconds | count | mean | half within | 90% | 99% | 99.9% | 99.99% | worst |
|---|---|---|---|---|---|---|---|---|
| transaction | 4000000 | 323.6 | 28.7 | 1376.3 | 3604.5 | 5767.2 | 8126.5 | 19505.0 |
| begin | 4000000 | 0.6 | 0.4 | 1.1 | 1.4 | 14.3 | 344.1 | 1171.0 |
| `get` that finds a value | 11506971 | 27.0 | 1.4 | 18.9 | 868.4 | 1245.2 | 2293.8 | 12993.1 |
| `get` that finds none | 1613036 | 9.3 | 2.5 | 3.8 | 29.7 | 983.0 | 1671.2 | 4355.1 |
| scan of a prefix | 2560008 | 332.5 | 24.6 | 1409.0 | 2752.5 | 4063.2 | 6422.5 | 14467.2 |
| buffer the writes of a record | 8000000 | 1.5 | 0.7 | 3.3 | 7.2 | 20.5 | 27.1 | 501.7 |
| commit | 4000000 | 25.9 | 20.0 | 47.1 | 96.3 | 458.8 | 3276.8 | 19480.7 |
| in it, `apply` of a record | 7999764 | 12.5 | 7.2 | 26.1 | 53.2 | 204.8 | 1441.8 | 19464.4 |
| in it, `apply` that ends a cycle | 236 | 249.9 | 249.9 | 278.5 | 327.6 | 327.6 | 327.6 | 327.6 |
| transaction of 128, while filling | 35944 | 5386.8 | 2490.4 | 12845.1 | 22544.4 | 30408.7 | 35651.6 | 45240.7 |

Slowest transactions, in milliseconds, and the second they ended at: 19.5 at 144.5, 16.1 at 1189.1, 15.0 at 1056.3, 14.7 at 220.1, 14.4 at 1059.6, 13.8 at 1119.1, 13.0 at 993.4, 12.1 at 0.2, 11.9 at 834.0, 11.9 at 776.7.

| | fill | steady |
|---|---|---|
| seconds | 196.1 | 1305.3 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 22559 MiB | 48420 MiB |
| written, as Linux sent to the disk | 22603 MiB | 48514 MiB |
| read from the disk | 2732 MiB | 53667 MiB |
| CPU seconds, all threads | 139.8 | 540.9 |
| slowest transaction, milliseconds | 45.2 | 19.5 |

| steady | |
|---|---|
| records a second, elapsed | 6129 |
| records a second, in the engine | 6180 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 6.97 |
| files at the end | 280, 1946 MiB |
| memory at most | 306 MiB |
| calls of merge operators | 8360678 |
| read | 19826997 found, 1613036 missing, digest cc5fb5db24664927 |
| contents | 8186514 pairs, digest 77fb7136f8f488f6 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 1510.1 s |
| of that, counted by Linux as waiting for a disk | 630.5 s |
| CPU time, all threads | 684.8 s |
| `nvme1n1`: read, written | 57741, 72254 MiB |
| speed, both ways | 90 MB/s |
| requests | 1404 a second, 63 KiB each |
| busy | 78% of the time |
| queue depth while busy | 2.0 |
