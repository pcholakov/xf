xf /mnt/ebs/xf-pauses/store retained=200000 helper=1 timeline=results/ebs-fast-helper1.csv batch=32 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 12500 | 5470.6 | 4849.7 | 17825.8 | 30408.7 | 283483.4 |
| begin | 12500 | 1.7 | 1.2 | 1.9 | 22.0 | 2389.6 |
| `get` that finds a value | 573967 | 14.0 | 1.5 | 655.4 | 1114.1 | 4704.6 |
| `get` that finds none | 82025 | 39.7 | 18.4 | 868.4 | 1212.4 | 6092.7 |
| scan of a prefix | 127988 | 402.3 | 44.0 | 2621.4 | 3407.9 | 8673.6 |
| buffer the writes of a record | 400000 | 1.8 | 0.9 | 9.0 | 20.5 | 205.6 |
| commit | 12500 | 389.9 | 311.3 | 753.7 | 18874.4 | 279823.0 |
| in it, `apply` of a record | 399989 | 11.3 | 6.3 | 39.9 | 184.3 | 279437.3 |
| in it, `apply` that ends a cycle | 11 | 199.8 | 200.7 | 253.8 | 253.8 | 253.8 |
| in it, `publish` | 11 | 17984.4 | 18350.1 | 19116.5 | 19116.5 | 19116.5 |

Slowest transactions, in milliseconds, and the second they ended at: 283.5 at 38.1, 59.6 at 25.2, 42.0 at 6.4, 39.7 at 0.7, 36.8 at 12.5, 36.5 at 29.9, 34.1 at 0.1, 33.5 at 19.0, 32.8 at 57.2, 32.7 at 0.2.

| | fill | steady |
|---|---|---|
| seconds | 166.2 | 68.7 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 23269 MiB | 2600 MiB |
| written, as Linux sent to the disk | 23314 MiB | 2605 MiB |
| read from the disk | 2255 MiB | 2240 MiB |
| CPU seconds, all threads | 100.3 | 23.2 |
| slowest transaction, milliseconds | 2288.7 | 283.5 |

| steady | |
|---|---|
| records a second, elapsed | 5825 |
| records a second, in the engine | 5849 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 7.49 |
| files at the end | 261, 1789 MiB |
| memory at most | 257 MiB |
| calls of merge operators | 2888521 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 247.9 s |
| of that, counted by Linux as waiting for a disk | 73.3 s |
| CPU time, all threads | 128.3 s |
| `nvme1n1`: read, written | 5605, 26343 MiB |
| speed, both ways | 135 MB/s |
| requests | 1224 a second, 108 KiB each |
| busy | 66% of the time |
| queue depth while busy | 3.1 |
