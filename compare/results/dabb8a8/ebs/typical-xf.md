xf /mnt/ebs/xf-compare/store retained=200000 timeline=results/ebs/typical-xf.csv records=400000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 819.6 | 167.9 | 6029.3 | 26738.7 | 293300.1 |
| begin | 200000 | 1.1 | 0.9 | 3.2 | 12.0 | 110.5 |
| `get` that finds a value | 573967 | 35.5 | 2.8 | 933.9 | 1212.4 | 4632.0 |
| `get` that finds none | 82025 | 181.7 | 120.8 | 1114.1 | 1343.5 | 3082.8 |
| scan of a prefix | 127988 | 718.8 | 507.9 | 2293.8 | 3211.3 | 9714.6 |
| buffer the writes of a record | 400000 | 1.6 | 0.8 | 6.8 | 15.1 | 184.5 |
| commit | 200000 | 179.0 | 77.8 | 1245.2 | 26214.4 | 293283.9 |
| in it, `apply` of a record | 399989 | 81.6 | 33.8 | 933.9 | 1736.7 | 72327.5 |
| in it, `apply` that ends a cycle | 11 | 239240.7 | 239075.3 | 270277.4 | 270277.4 | 270277.4 |
| in it, `publish` | 11 | 22920.1 | 23593.0 | 24597.3 | 24597.3 | 24597.3 |

Slowest transactions, in milliseconds, and the second they ended at: 293.3 at 105.9, 285.2 at 119.5, 283.6 at 50.5, 269.2 at 11.1, 266.5 at 24.5, 260.0 at 133.0, 258.1 at 78.6, 246.3 at 36.8, 245.8 at 148.7, 245.4 at 91.7.

| | fill | steady |
|---|---|---|
| seconds | 399.7 | 164.4 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23487 MiB | 2365 MiB |
| written, as Linux sent to the disk | 23494 MiB | 2366 MiB |
| read from the disk | 3182 MiB | 2420 MiB |
| CPU seconds, all threads | 353.3 | 102.9 |
| slowest transaction, milliseconds | 286.9 | 293.3 |

| steady | |
|---|---|
| records a second, elapsed | 2434 |
| records a second, in the engine | 2440 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| written for each byte received, settled | 6.80 |
| files at the end | 1755 MiB |
| memory at most | 410 MiB |
| calls of merge operators | 4880933 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 578.5 s |
| of that, counted by Linux as waiting for a disk | 86.0 s |
| CPU time, all threads | 463.8 s |
| `nvme1n1`: read, written | 6660, 26018 MiB |
| speed, both ways | 59 MB/s |
| requests | 476 a second, 122 KiB each |
| busy | 21% of the time |
| queue depth while busy | 3.8 |
