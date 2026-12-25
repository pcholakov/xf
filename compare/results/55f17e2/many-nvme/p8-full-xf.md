xf /mnt/nvme/xf-v4/store partitions=8 retained=200000 timeline=results/nvme/p8-full-xf.csv helper=1 batch=2 records=2000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 8000000 | 105.9 | 35.8 | 983.0 | 2424.8 | 8401.6 |
| begin | 8000000 | 1.1 | 0.8 | 3.1 | 18.9 | 5715.5 |
| `get` that finds a value | 22980792 | 6.0 | 1.9 | 44.0 | 344.1 | 4941.0 |
| `get` that finds none | 3259249 | 3.7 | 2.7 | 25.1 | 143.4 | 4406.2 |
| scan of a prefix | 5120060 | 57.2 | 21.5 | 458.8 | 835.6 | 6602.5 |
| buffer the writes of a record | 16000000 | 1.4 | 0.7 | 6.9 | 16.9 | 980.3 |
| commit | 8000000 | 46.5 | 24.6 | 753.7 | 2293.8 | 8388.5 |
| in it, `apply` of a record | 15999528 | 22.5 | 9.0 | 262.1 | 1605.6 | 8376.0 |
| in it, `apply` that ends a cycle | 472 | 292.0 | 270.3 | 671.7 | 971.4 | 971.4 |

Slowest transactions, in milliseconds, and the second they ended at: 8.3 at 27.5, 7.4 at 97.9, 7.3 at 29.4, 7.2 at 53.4, 7.0 at 26.0, 6.9 at 11.7, 6.7 at 7.9, 6.6 at 40.3, 6.6 at 42.1, 6.5 at 75.1.

| | fill | steady |
|---|---|---|
| seconds | 132.8 | 109.2 |
| received, keys and values | 31786 MiB | 13917 MiB |
| written, as the program asked | 107673 MiB | 59022 MiB |
| written, as Linux sent to the disk | 107878 MiB | 59135 MiB |
| read from the disk | 2145 MiB | 23872 MiB |
| CPU seconds, all threads | 1430.5 | 1142.5 |
| slowest transaction, milliseconds | 35.9 | 8.4 |

| steady | |
|---|---|
| records a second, elapsed | 146510 |
| records a second, in the engine | 151067 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.25 |
| files at the end | 2243, 8977 MiB |
| memory at most | 2160 MiB |
| calls of merge operators | 32363359 |
| read | 39620910 found, 3259249 missing, digest b23aef7ecdd129d6 |
| contents | 65358898 pairs, digest caf940c6e3379c8c |

| | |
|---|---|
| memory limit, and most used | 8G, 8192 MiB |
| time | 279.4 s |
| of that, counted by Linux as waiting for a disk | 13.0 s |
| CPU time, all threads | 2607.4 s |
| `nvme2n1`: read, written | 29357, 171176 MiB |
| speed, both ways | 753 MB/s |
| requests | 10218 a second, 72 KiB each |
| busy | 40% of the time |
| queue depth while busy | 5.2 |
