xf /mnt/ebs/xf-v4/store retained=2000000 timeline=results/ebs/large-paced-xf.csv helper=1 batch=32 rate=1000 records=300000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 168838 | 965.4 | 17.9 | 13369.3 | 26738.7 | 78845.6 |
| begin | 168838 | 1.2 | 0.8 | 1.7 | 11.0 | 2688.6 |
| `get` that finds a value | 431992 | 103.3 | 2.2 | 1081.3 | 2162.7 | 8948.3 |
| `get` that finds none | 59988 | 18.8 | 4.6 | 786.4 | 1146.9 | 3516.9 |
| scan of a prefix | 95980 | 1163.1 | 917.5 | 4325.4 | 6684.7 | 10012.1 |
| buffer the writes of a record | 300000 | 1.8 | 0.8 | 9.0 | 18.9 | 427.0 |
| commit | 168838 | 29.0 | 12.0 | 241.7 | 589.8 | 6122.7 |
| in it, `apply` of a record | 299991 | 15.5 | 9.7 | 64.5 | 204.8 | 3665.8 |
| in it, `apply` that ends a cycle | 9 | 2124.7 | 1933.3 | 3165.4 | 3165.4 | 3165.4 |
| record, from arrival to commit | 300000 | 5902.2 | 1409.0 | 45088.8 | 83886.1 | 133315.9 |

Slowest transactions, in milliseconds, and the second they ended at: 78.8 at 1.4, 65.0 at 2.9, 61.3 at 1.1, 59.7 at 1.0, 55.8 at 224.2, 55.2 at 3.0, 53.0 at 3.2, 51.2 at 3.1, 49.9 at 227.2, 49.0 at 231.9.

| | fill | steady |
|---|---|---|
| seconds | 2893.9 | 300.0 |
| received, keys and values | 39727 MiB | 261 MiB |
| written, as the program asked | 197779 MiB | 1463 MiB |
| written, as Linux sent to the disk | 198146 MiB | 1466 MiB |
| read from the disk | 74685 MiB | 3785 MiB |
| CPU seconds, all threads | 2235.2 | 38.2 |
| slowest transaction, milliseconds | 135.7 | 78.8 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 1841 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 5.62 |
| files at the end | 1997, 8148 MiB |
| memory at most | 641 MiB |
| calls of merge operators | 26234703 |
| read | 743920 found, 59988 missing, digest 8a549b715bccfb8e |
| contents | 78401714 pairs, digest 74fa6346769e3c2e |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 3290.8 s |
| of that, counted by Linux as waiting for a disk | 623.6 s |
| CPU time, all threads | 2321.2 s |
| `nvme1n1`: read, written | 86277, 203586 MiB |
| speed, both ways | 92 MB/s |
| requests | 833 a second, 108 KiB each |
| busy | 52% of the time |
| queue depth while busy | 2.5 |
