xf /mnt/ebs/xf-compare/v3/store retained=200000 timeline=results/ebs/typical-xf.csv helper=1 records=400000 batch=2

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 162.9 | 27.1 | 2162.7 | 6422.5 | 14073.3 |
| begin | 200000 | 0.8 | 0.5 | 1.7 | 17.4 | 1170.5 |
| `get` that finds a value | 573967 | 11.5 | 1.4 | 65.5 | 950.3 | 2935.2 |
| `get` that finds none | 82025 | 3.4 | 2.1 | 21.5 | 327.7 | 1181.9 |
| scan of a prefix | 127988 | 135.2 | 19.5 | 1671.2 | 2424.8 | 5810.3 |
| buffer the writes of a record | 400000 | 1.2 | 0.6 | 6.1 | 17.9 | 322.2 |
| commit | 200000 | 38.7 | 18.9 | 262.1 | 6029.3 | 14068.6 |
| in it, `apply` of a record | 399989 | 18.7 | 6.5 | 51.2 | 1867.8 | 14057.7 |
| in it, `apply` that ends a cycle | 11 | 202.6 | 208.9 | 238.8 | 238.8 | 238.8 |

Slowest transactions, in milliseconds, and the second they ended at: 14.1 at 30.7, 11.7 at 18.8, 11.4 at 13.8, 11.4 at 28.8, 11.3 at 13.8, 11.1 at 13.5, 10.9 at 31.6, 10.9 at 18.2, 10.6 at 18.8, 10.6 at 31.5.

| | fill | steady |
|---|---|---|
| seconds | 162.9 | 33.0 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 13414 MiB | 1487 MiB |
| written, as Linux sent to the disk | 13440 MiB | 1490 MiB |
| read from the disk | 417 MiB | 547 MiB |
| CPU seconds, all threads | 145.4 | 23.2 |
| slowest transaction, milliseconds | 31.8 | 14.1 |

| steady | |
|---|---|
| records a second, elapsed | 12132 |
| records a second, in the engine | 12280 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 4.28 |
| files at the end | 264, 1062 MiB |
| memory at most | 276 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 202.9 s |
| of that, counted by Linux as waiting for a disk | 30.4 s |
| CPU time, all threads | 172.6 s |
| `nvme1n1`: read, written | 1348, 15208 MiB |
| speed, both ways | 86 MB/s |
| requests | 677 a second, 123 KiB each |
| busy | 40% of the time |
| queue depth while busy | 3.2 |
