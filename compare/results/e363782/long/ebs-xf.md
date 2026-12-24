xf /mnt/ebs/xf-compare/store retained=200000 timeline=results-long/ebs/long-xf.csv records=8000000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4000000 | 706.3 | 53.2 | 5767.2 | 18350.1 | 109250.5 |
| begin | 4000000 | 1.1 | 0.8 | 2.9 | 14.8 | 221.8 |
| `get` that finds a value | 11506971 | 50.1 | 2.2 | 1032.2 | 1933.3 | 8431.0 |
| `get` that finds none | 1613036 | 254.9 | 22.5 | 1933.3 | 2752.5 | 11285.1 |
| scan of a prefix | 2560008 | 509.0 | 50.2 | 3276.8 | 4128.8 | 11383.9 |
| buffer the writes of a record | 8000000 | 1.6 | 0.8 | 7.0 | 19.5 | 1112.6 |
| commit | 4000000 | 129.2 | 25.6 | 1376.3 | 17825.8 | 106993.7 |
| in it, `apply` of a record | 7999764 | 61.0 | 10.5 | 1048.6 | 2228.2 | 49362.7 |
| in it, `apply` that ends a cycle | 236 | 77009.4 | 77594.6 | 83886.1 | 84005.4 | 84005.4 |
| in it, `publish` | 236 | 22783.2 | 23068.7 | 25290.2 | 25290.2 | 25290.2 |

Slowest transactions, in milliseconds, and the second they ended at: 109.3 at 1288.8, 107.0 at 1553.0, 106.5 at 761.2, 106.3 at 652.3, 105.9 at 664.4, 105.8 at 2484.2, 105.7 at 748.4, 105.7 at 2122.3, 105.3 at 1987.0, 105.3 at 237.6.

| | fill | steady |
|---|---|---|
| seconds | 168.8 | 2834.9 |
| received, keys and values | 3973 MiB | 6959 MiB |
| written, as the program asked | 23587 MiB | 49072 MiB |
| written, as Linux sent to the disk | 23594 MiB | 49088 MiB |
| read from the disk | 2833 MiB | 79761 MiB |
| CPU seconds, all threads | 120.2 | 675.9 |
| slowest transaction, milliseconds | 95.4 | 109.3 |

| steady | |
|---|---|
| records a second, elapsed | 2822 |
| records a second, in the engine | 2832 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.05 |
| files at the end | 2609 MiB |
| memory at most | 309 MiB |
| calls of merge operators | 10684792 |
| read | 19826997 found, 1613036 missing, digest 8cf16ab7b9052145 |
| contents | 8186514 pairs, digest 07a36107ce42a532 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 3022.9 s |
| of that, counted by Linux as waiting for a disk | 1551.9 s |
| CPU time, all threads | 803.0 s |
| `nvme1n1`: read, written | 84515, 73173 MiB |
| speed, both ways | 55 MB/s |
| requests | 1224 a second, 44 KiB each |
| busy | 70% of the time |
| queue depth while busy | 1.7 |
