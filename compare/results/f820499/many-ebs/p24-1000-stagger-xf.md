xf /mnt/ebs/xf-v4/store partitions=24 retained=200000 timeline=results/ebs/p24-1000-stagger-xf.csv stagger=140000 helper=1 batch=32 rate=1000 records=200000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 4794342 | 64.0 | 16.4 | 966.7 | 1966.1 | 8465.2 |
| begin | 4794342 | 1.2 | 1.0 | 2.4 | 10.0 | 1411.5 |
| `get` that finds a value | 6887694 | 8.3 | 2.2 | 39.9 | 704.5 | 4229.4 |
| `get` that finds none | 984441 | 4.2 | 3.3 | 26.6 | 46.1 | 2483.9 |
| scan of a prefix | 1536140 | 102.6 | 19.5 | 1212.4 | 1605.6 | 5541.6 |
| buffer the writes of a record | 4800000 | 1.4 | 0.7 | 6.0 | 10.2 | 765.8 |
| commit | 4794342 | 15.8 | 10.8 | 62.5 | 204.8 | 3543.5 |
| in it, `apply` of a record | 4799859 | 15.1 | 10.0 | 61.4 | 196.6 | 3542.4 |
| in it, `apply` that ends a cycle | 141 | 281.5 | 270.3 | 458.8 | 521.4 | 521.4 |
| record, from arrival to commit | 4800000 | 127.3 | 75.8 | 1081.3 | 2162.7 | 15726.3 |

Slowest transactions, in milliseconds, and the second they ended at: 8.5 at 0.5, 7.7 at 0.5, 7.4 at 1.9, 6.8 at 0.2, 6.7 at 5.8, 6.0 at 36.1, 5.9 at 5.6, 5.9 at 0.0, 5.4 at 0.7, 5.4 at 1.5.

| | fill | steady |
|---|---|---|
| seconds | 687.0 | 200.0 |
| received, keys and values | 96758 MiB | 4175 MiB |
| written, as the program asked | 328234 MiB | 17774 MiB |
| written, as Linux sent to the disk | 328859 MiB | 17808 MiB |
| read from the disk | 7698 MiB | 5529 MiB |
| CPU seconds, all threads | 4295.8 | 341.3 |
| slowest transaction, milliseconds | 506.7 | 8.5 |

| steady | |
|---|---|
| records a second, elapsed | 23999 |
| records a second, in the engine | 375436 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.27 |
| files at the end | 6143, 24707 MiB |
| memory at most | 5895 MiB |
| calls of merge operators | 67075621 |
| read | 11880114 found, 984441 missing, digest 7df71ea1fb9a5087 |
| contents | 195642030 pairs, digest 13a44c39b4d394c2 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 991.4 s |
| of that, counted by Linux as waiting for a disk | 463.9 s |
| CPU time, all threads | 4699.2 s |
| `nvme1n1`: read, written | 21985, 353365 MiB |
| speed, both ways | 397 MB/s |
| requests | 2399 a second, 162 KiB each |
| busy | 91% of the time |
| queue depth while busy | 20.9 |
