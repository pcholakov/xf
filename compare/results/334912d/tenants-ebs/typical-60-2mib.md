133 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 39.4 MiB for 32.0 MiB received in the cycle
11 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 28.4 MiB for 32.0 MiB received in the cycle
group /mnt/ebs/xf-together/store retained=200000 timeline=results-ebs/typical-60-2mib.csv tenants=60 table_kib=2048 batch=2 records=400000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 200000 | 327.4 | 46.1 | 5374.0 | 8126.5 | 2032997.6 |
| begin | 200000 | 0.1 | 0.1 | 0.3 | 0.4 | 33.0 |
| `get` that finds a value | 573967 | 10.2 | 2.0 | 38.9 | 917.5 | 3079.2 |
| `get` that finds none | 82025 | 3.6 | 2.6 | 24.1 | 43.0 | 1166.3 |
| scan of a prefix | 127988 | 105.8 | 30.7 | 1212.4 | 1900.5 | 6688.2 |
| buffer the writes of a record | 400000 | 1.4 | 1.1 | 6.7 | 16.9 | 193.7 |
| commit | 200000 | 226.0 | 30.2 | 5242.9 | 7733.2 | 2032942.7 |
| in it, `apply` in one store | 767976 | 33.7 | 3.6 | 258.0 | 7077.9 | 14262.0 |
| in it, `apply` that ends a cycle, all stores | 11 | 870513.0 | 822083.6 | 1201058.3 | 1201058.3 | 1201058.3 |
| in it, `publish`, all stores | 11 | 846748.5 | 838860.8 | 881950.8 | 881950.8 | 881950.8 |

Slowest transactions, in milliseconds, and the second they ended at: 2033.0 at 60.3, 1981.3 at 40.5, 1818.8 at 53.2, 1751.3 at 6.9, 1725.4 at 22.1, 1683.4 at 11.7, 1677.1 at 47.5, 1653.0 at 17.1, 1583.1 at 26.6, 1528.8 at 35.5.

| | fill | steady |
|---|---|---|
| seconds | 443.3 | 65.9 |
| received, keys and values | 3973 MiB | 348 MiB |
| written, as the program asked | 10577 MiB | 1135 MiB |
| written, as Linux sent to the disk | 10706 MiB | 1146 MiB |
| read from the disk | 1132 MiB | 601 MiB |
| CPU seconds, all threads | 134.6 | 22.4 |
| slowest transaction, milliseconds | 4236.9 | 2033.0 |

| steady | |
|---|---|
| records a second, elapsed | 6073 |
| records a second, in the engine | 6108 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 3.29 |
| files at the end | 1396, 1038 MiB |
| memory at most | 318 MiB |
| calls of merge operators | 2891541 |
| read | 989935 found, 82025 missing, digest 98bba5bca2be5e25 |
| contents | 8153498 pairs, digest 90802ebd1d448d88 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 518.8 s |
| of that, counted by Linux as waiting for a disk | 139.6 s |
| CPU time, all threads | 162.6 s |
| `nvme1n1`: read, written | 2161, 14240 MiB |
| speed, both ways | 33 MB/s |
| requests | 568 a second, 57 KiB each |
| busy | 62% of the time |
| queue depth while busy | 1.3 |
