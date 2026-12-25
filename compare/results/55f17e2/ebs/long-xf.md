xf /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/long-xf.csv helper=1 records=8000000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4000000 | 177.4 | 27.6 | 2162.7 | 6029.3 | 19839.2 |
| begin | 4000000 | 0.7 | 0.5 | 1.7 | 16.4 | 4382.9 |
| `get` that finds a value | 11506971 | 11.4 | 1.4 | 49.2 | 983.0 | 4817.5 |
| `get` that finds none | 1613036 | 5.9 | 2.2 | 25.1 | 901.1 | 4812.9 |
| scan of a prefix | 2560008 | 154.6 | 20.0 | 1802.2 | 2687.0 | 18333.6 |
| buffer the writes of a record | 8000000 | 1.3 | 0.6 | 6.3 | 17.4 | 568.2 |
| commit | 4000000 | 40.0 | 18.9 | 245.8 | 5767.2 | 16754.7 |
| in it, `apply` of a record | 7999764 | 19.4 | 6.8 | 54.3 | 2162.7 | 16746.2 |
| in it, `apply` that ends a cycle | 236 | 431.7 | 221.2 | 1376.3 | 1600.8 | 1600.8 |

Slowest transactions, in milliseconds, and the second they ended at: 19.8 at 467.1, 16.8 at 699.2, 16.6 at 624.7, 16.0 at 545.4, 16.0 at 685.2, 15.9 at 445.4, 15.9 at 70.2, 15.8 at 413.0, 15.8 at 318.9, 15.7 at 42.0.

| | fill | steady |
|---|---|---|
| seconds | 158.6 | 717.9 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 13414 MiB | 29515 MiB |
| written, as Linux sent to the disk | 13440 MiB | 29572 MiB |
| read from the disk | 418 MiB | 15572 MiB |
| CPU seconds, all threads | 142.1 | 485.9 |
| slowest transaction, milliseconds | 60.6 | 19.8 |

| steady | |
|---|---|
| records a second, elapsed | 11143 |
| records a second, in the engine | 11272 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.25 |
| files at the end | 280, 1132 MiB |
| memory at most | 308 MiB |
| calls of merge operators | 8360678 |
| read | 19826997 found, 1613036 missing, digest 8cf16ab7b9052145 |
| contents | 8186514 pairs, digest 07a36107ce42a532 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 884.4 s |
| of that, counted by Linux as waiting for a disk | 258.1 s |
| CPU time, all threads | 632.8 s |
| `nvme1n1`: read, written | 16447, 43880 MiB |
| speed, both ways | 72 MB/s |
| requests | 1125 a second, 62 KiB each |
| busy | 60% of the time |
| queue depth while busy | 2.2 |
