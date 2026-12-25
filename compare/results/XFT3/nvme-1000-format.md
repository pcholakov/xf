xf /mnt/nvme/xf-pauses-e/store retained=200000 helper=1 batch=32 timeline=results/nvme-1000-format.csv rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 99992 | 35.8 | 11.8 | 401.4 | 655.4 | 3383.9 |
| begin | 99992 | 0.8 | 0.7 | 0.9 | 4.0 | 2111.6 |
| `get` that finds a value | 143465 | 5.6 | 1.6 | 114.7 | 155.6 | 487.8 |
| `get` that finds none | 20536 | 2.5 | 2.0 | 18.4 | 37.9 | 137.4 |
| scan of a prefix | 32020 | 44.7 | 17.4 | 278.5 | 417.8 | 2824.9 |
| buffer the writes of a record | 100000 | 1.0 | 0.5 | 4.5 | 5.8 | 204.1 |
| commit | 99992 | 11.2 | 7.3 | 39.9 | 180.2 | 2942.1 |
| in it, `apply` of a record | 99997 | 10.5 | 6.8 | 38.9 | 180.2 | 2118.9 |
| in it, `apply` that ends a cycle | 3 | 213.3 | 172.0 | 309.2 | 309.2 | 309.2 |
| in it, `publish` | 3 | 2243.0 | 2228.2 | 2771.9 | 2771.9 | 2771.9 |
| record, from arrival to commit | 100000 | 91.4 | 67.6 | 458.8 | 753.7 | 3444.2 |

Slowest transactions, in milliseconds, and the second they ended at: 3.4 at 27.9, 2.9 at 97.7, 2.4 at 63.8, 2.1 at 95.7, 2.1 at 63.9, 2.1 at 61.8, 2.1 at 30.0, 1.8 at 30.0, 1.7 at 30.0, 1.6 at 59.8.

| | fill | steady |
|---|---|---|
| seconds | 109.1 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 13776 MiB | 524 MiB |
| written, as Linux sent to the disk | 13802 MiB | 525 MiB |
| read from the disk | 329 MiB | 175 MiB |
| CPU seconds, all threads | 135.0 | 6.8 |
| slowest transaction, milliseconds | 1076.2 | 3.4 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 27929 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 6.03 |
| files at the end | 251, 1005 MiB |
| memory at most | 270 MiB |
| calls of merge operators | 2672873 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 213.1 s |
| of that, counted by Linux as waiting for a disk | 3.2 s |
| CPU time, all threads | 145.6 s |
| `nvme2n1`: read, written | 871, 14589 MiB |
| speed, both ways | 76 MB/s |
| requests | 785 a second, 95 KiB each |
| busy | 3% of the time |
| queue depth while busy | 6.1 |
