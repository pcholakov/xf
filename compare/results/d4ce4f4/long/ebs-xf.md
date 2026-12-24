xf /mnt/ebs/xf-levels/store retained=200000 batch=2 records=6000000 timeline=results/ebs-1-base.csv

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 3000000 | 655.8 | 43.0 | 5374.0 | 18350.1 | 119653.6 |
| begin | 3000000 | 1.1 | 0.9 | 3.1 | 15.4 | 572.0 |
| `get` that finds a value | 8627690 | 42.0 | 1.7 | 983.0 | 1835.0 | 10845.8 |
| `get` that finds none | 1212318 | 233.0 | 22.5 | 1802.2 | 2490.4 | 11538.8 |
| scan of a prefix | 1920032 | 482.5 | 49.2 | 3145.7 | 3997.7 | 13273.1 |
| buffer the writes of a record | 6000000 | 1.7 | 0.8 | 6.9 | 19.5 | 839.2 |
| commit | 3000000 | 127.7 | 26.6 | 1343.5 | 17825.8 | 117395.3 |
| in it, `apply` of a record | 5999823 | 60.1 | 11.0 | 1015.8 | 2162.7 | 46988.1 |
| in it, `apply` that ends a cycle | 177 | 78835.2 | 79691.8 | 85983.2 | 96148.8 | 96148.8 |
| in it, `publish` | 177 | 23069.8 | 23593.0 | 25690.1 | 27006.7 | 27006.7 |

Slowest transactions, in milliseconds, and the second they ended at: 119.7 at 1157.3, 109.8 at 1448.4, 109.6 at 738.3, 109.3 at 1182.0, 108.9 at 542.0, 108.3 at 379.0, 108.0 at 1254.5, 107.9 at 150.0, 106.9 at 165.7, 106.6 at 66.4.

| | fill | steady |
|---|---|---|
| seconds | 165.4 | 1974.7 |
| received, keys and values | 3973 MiB | 5219 MiB |
| written, as the program asked | 23587 MiB | 36445 MiB |
| written, as Linux sent to the disk | 23594 MiB | 36456 MiB |
| read from the disk | 2834 MiB | 57105 MiB |
| CPU seconds, all threads | 118.7 | 472.8 |
| slowest transaction, milliseconds | 97.1 | 119.7 |

| steady | |
|---|---|
| records a second, elapsed | 3038 |
| records a second, in the engine | 3050 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 6.99 |
| files at the end | 2591 MiB |
| memory at most | 322 MiB |
| calls of merge operators | 9134232 |
| read | 14867794 found, 1212318 missing, digest d9a31eb2addafed9 |
| contents | 8184096 pairs, digest e56ef77c89dfb8c2 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 2159.6 s |
| of that, counted by Linux as waiting for a disk | 1108.4 s |
| CPU time, all threads | 598.0 s |
| `nvme1n1`: read, written | 61816, 60451 MiB |
| speed, both ways | 59 MB/s |
| requests | 1246 a second, 47 KiB each |
| busy | 72% of the time |
| queue depth while busy | 1.7 |
