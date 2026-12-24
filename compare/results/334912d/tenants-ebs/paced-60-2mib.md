133 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 39.4 MiB for 32.0 MiB received in the cycle
3 cycles; 61 stores, of which 61.0 had writes in each; the `apply` that ends one wrote 26.5 MiB for 32.0 MiB received in the cycle
group /mnt/ebs/xf-together/store retained=200000 timeline=results-ebs/paced-60-2mib.csv tenants=60 table_kib=2048 batch=32 rate=1000 records=100000

| microseconds | count | mean | half within | 99% | 99.9% | worst |
|---|---|---|---|---|---|---|
| transaction | 90328 | 203.2 | 20.5 | 2883.6 | 7733.2 | 1791191.9 |
| begin | 90328 | 0.1 | 0.1 | 0.3 | 0.4 | 19.6 |
| `get` that finds a value | 143465 | 18.0 | 2.6 | 802.8 | 1048.6 | 2444.9 |
| `get` that finds none | 20536 | 4.8 | 3.3 | 26.1 | 63.5 | 1505.6 |
| scan of a prefix | 32020 | 120.0 | 33.8 | 1474.6 | 2031.6 | 3466.2 |
| buffer the writes of a record | 100000 | 1.9 | 1.3 | 7.6 | 18.4 | 281.9 |
| commit | 90328 | 128.9 | 13.8 | 933.9 | 7471.1 | 1791126.6 |
| in it, `apply` in one store | 191996 | 33.5 | 4.2 | 241.7 | 7077.9 | 12434.7 |
| in it, `apply` that ends a cycle, all stores | 3 | 842686.6 | 822083.6 | 910772.4 | 910772.4 | 910772.4 |
| in it, `publish`, all stores | 3 | 851354.4 | 872415.2 | 876846.0 | 876846.0 | 876846.0 |
| record, from arrival to commit | 100000 | 47607.7 | 84.0 | 1409286.1 | 1711276.0 | 1794230.3 |

Slowest transactions, in milliseconds, and the second they ended at: 1791.2 at 29.6, 1665.0 at 63.4, 1636.4 at 97.2, 12.8 at 3.2, 12.4 at 87.7, 12.3 at 25.4, 11.6 at 66.6, 11.4 at 1.7, 11.3 at 3.2, 10.6 at 29.8.

| | fill | steady |
|---|---|---|
| seconds | 443.8 | 100.0 |
| received, keys and values | 3973 MiB | 87 MiB |
| written, as the program asked | 10577 MiB | 268 MiB |
| written, as Linux sent to the disk | 10706 MiB | 270 MiB |
| read from the disk | 1155 MiB | 181 MiB |
| CPU seconds, all threads | 135.4 | 6.8 |
| slowest transaction, milliseconds | 4403.1 | 1791.2 |

| steady | |
|---|---|
| records a second, elapsed | 1000 |
| records a second, in the engine | 5449 |
| bytes in a record | 912 |
| seconds to settle afterwards | 0.0 |
| CPU seconds to settle | 0.0 |
| written for each byte received, settled | 3.11 |
| files at the end | 1221, 886 MiB |
| memory at most | 288 MiB |
| calls of merge operators | 2672546 |
| read | 247523 found, 20536 missing, digest 2ebbedfc8ffdf737 |
| contents | 8148888 pairs, digest 7a7a6ff9ab81de46 |

| | |
|---|---|
| memory limit, and most used | 1G, 1024 MiB |
| time | 552.5 s |
| of that, counted by Linux as waiting for a disk | 125.5 s |
| CPU time, all threads | 147.6 s |
| `nvme1n1`: read, written | 1702, 13186 MiB |
| speed, both ways | 28 MB/s |
| requests | 469 a second, 59 KiB each |
| busy | 52% of the time |
| queue depth while busy | 1.3 |
