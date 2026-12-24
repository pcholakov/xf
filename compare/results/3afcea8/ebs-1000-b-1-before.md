xf /mnt/ebs/xf-pauses-h/store retained=200000 helper=1 batch=32 timeline=results/ebs-1000-b-1-before.csv rate=1000 records=60000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 58781 | 113.1 | 15.9 | 2162.7 | 3538.9 | 17927.0 |
| begin | 58781 | 0.9 | 0.8 | 2.0 | 5.8 | 2072.9 |
| `get` that finds a value | 86069 | 24.7 | 2.2 | 884.7 | 1114.1 | 4156.1 |
| `get` that finds none | 12333 | 4.2 | 2.9 | 26.1 | 55.3 | 995.7 |
| scan of a prefix | 19232 | 177.8 | 41.0 | 1900.5 | 2883.6 | 4334.1 |
| buffer the writes of a record | 60000 | 1.5 | 0.7 | 7.0 | 8.7 | 159.7 |
| commit | 58781 | 15.5 | 9.7 | 59.4 | 129.0 | 17922.8 |
| in it, `apply` of a record | 59999 | 14.1 | 9.0 | 55.3 | 163.8 | 945.9 |
| in it, `apply` that ends a cycle | 1 | 291.6 | 291.6 | 291.6 | 291.6 | 291.6 |
| in it, `publish` | 1 | 17628.7 | 17628.7 | 17628.7 | 17628.7 | 17628.7 |
| record, from arrival to commit | 60000 | 224.3 | 73.7 | 2555.9 | 5111.8 | 24971.1 |

Slowest transactions, in milliseconds, and the second they ended at: 17.9 at 30.0, 8.0 at 30.0, 6.8 at 5.5, 6.7 at 11.1, 6.7 at 49.9, 5.8 at 31.1, 5.8 at 2.3, 5.3 at 56.7, 5.1 at 11.4, 5.1 at 31.3.

| | fill | steady |
|---|---|---|
| seconds | 175.9 | 60.0 |
| received, keys and values | 3973 MiB | 52 MiB |
| written, as the program asked | 13773 MiB | 261 MiB |
| written, as Linux sent to the disk | 13799 MiB | 262 MiB |
| read from the disk | 318 MiB | 91 MiB |
| CPU seconds, all threads | 156.7 | 4.9 |
| slowest transaction, milliseconds | 1947.3 | 17.9 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 9023 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 5.01 |
| files at the end | 247, 1001 MiB |
| memory at most | 269 MiB |
| calls of merge operators | 2643766 |
| read | 148559 found, 12333 missing, digest 7c573cd843f86ee2 |
| contents | 8148252 pairs, digest 7a9eed9653ac000f |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 243.1 s |
| of that, counted by Linux as waiting for a disk | 27.0 s |
| CPU time, all threads | 166.0 s |
| `nvme1n1`: read, written | 807, 14316 MiB |
| speed, both ways | 65 MB/s |
| requests | 431 a second, 148 KiB each |
| busy | 27% of the time |
| queue depth while busy | 3.4 |
