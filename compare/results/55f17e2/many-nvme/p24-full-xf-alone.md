xf /mnt/nvme/xf-v4/store partitions=24 retained=200000 timeline=results/nvme/p24-full-xf-alone.csv helper=0 batch=2 records=2000000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 24000000 | 252.6 | 67.6 | 3014.7 | 5374.0 | 21665.4 |
| begin | 24000000 | 1.1 | 0.9 | 1.9 | 15.9 | 5554.7 |
| `get` that finds a value | 68941437 | 10.1 | 2.3 | 49.2 | 1409.0 | 8748.5 |
| `get` that finds none | 9778677 | 5.5 | 3.2 | 28.7 | 557.1 | 7277.4 |
| scan of a prefix | 15360184 | 119.8 | 26.6 | 1998.8 | 3604.5 | 9092.6 |
| buffer the writes of a record | 48000000 | 2.0 | 0.8 | 7.7 | 20.0 | 5022.4 |
| commit | 24000000 | 139.6 | 41.0 | 1605.6 | 4849.7 | 21653.1 |
| in it, `apply` of a record | 47998584 | 68.7 | 18.9 | 589.8 | 3670.0 | 18996.2 |
| in it, `apply` that ends a cycle | 1416 | 2059.4 | 1835.0 | 5636.1 | 6684.7 | 6709.8 |
| in it, `publish` | 1416 | 5001.6 | 4718.6 | 11272.2 | 14942.2 | 16703.1 |

Slowest transactions, in milliseconds, and the second they ended at: 19.4 at 101.8, 13.7 at 165.1, 13.5 at 197.1, 12.6 at 88.3, 12.3 at 137.5, 12.3 at 106.0, 12.2 at 191.4, 11.9 at 206.2, 11.8 at 139.6, 11.4 at 50.0.

| | fill | steady |
|---|---|---|
| seconds | 310.9 | 260.8 |
| received, keys and values | 95359 MiB | 41752 MiB |
| written, as the program asked | 322107 MiB | 177454 MiB |
| written, as Linux sent to the disk | 322720 MiB | 177793 MiB |
| read from the disk | 5280 MiB | 62809 MiB |
| CPU seconds, all threads | 4915.8 | 4018.0 |
| slowest transaction, milliseconds | 129.9 | 21.7 |

| steady | |
|---|---|
| records a second, elapsed | 184056 |
| records a second, in the engine | 190044 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.26 |
| files at the end | 6581, 26250 MiB |
| memory at most | 6302 MiB |
| calls of merge operators | 96977311 |
| read | 118861825 found, 9778677 missing, digest f1689dfef207fc59 |
| contents | 196079605 pairs, digest 30c9c9a2e6c811a5 |

| | |
|---|---|
| memory limit, and most used | 24G, 24576 MiB |
| time | 685.5 s |
| of that, counted by Linux as waiting for a disk | 36.2 s |
| CPU time, all threads | 9035.7 s |
| `nvme2n1`: read, written | 77777, 512130 MiB |
| speed, both ways | 902 MB/s |
| requests | 11772 a second, 75 KiB each |
| busy | 40% of the time |
| queue depth while busy | 6.1 |
