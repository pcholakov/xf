# Credits and Prior Art

`xf` invents few ideas from scratch. Most of its design comes from systems, papers, and engineering habits tested in production elsewhere.

## Direct influences

- **Joran Greef and [TigerBeetle](https://tigerbeetle.com)** — The biggest influence on `xf`: deterministic LSM compaction and byte-identical replicas, odd/even cycle pacing, deterministic simulation, and [TigerStyle](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md) (70-line functions, paired release-mode assertions, explicit bounds, no recursion, and putting safety and predictability ahead of convenience).
- **Martin Thompson and [Aeron](https://aeron.io) / Mechanical Sympathy** — Cache-line layout, single-writer design, in-place decoding over byte buffers, separating bounded work from waiting, always-on wait-free counters, monotonic clocks, and measuring tail latency without coordinated omission (alongside Gil Tene's [HdrHistogram](https://hdrhistogram.org)).
- **Kyle Kingsbury and [Jepsen](https://jepsen.io)** — Nemesis-style fault injection (`Nemesis` in `disk/tests/simulation_tests.blood`), linearizable history checking, and testing durability and consistency claims against real crashes and failing filesystems rather than taking them on faith.
- **The Amazon Principal Engineering community and AWS operational practices** — Working backwards from failure modes: failing loudly instead of overloading silently, hard resource bounds, steady performance over peak bursts, and systems operators can size (see the [Amazon Builders' Library](https://aws.amazon.com/builders-library/)).

## Storage engines and distributed systems

- **[FoundationDB](https://www.foundationdb.org)** — Seeded single-thread deterministic simulation and fault injection (`disk/tests/simulation_tests.blood`, `disk/tests/turns_tests.blood`), separating pure state-machine logic from swappable disk and lock services so rare concurrency and crash bugs replay from one seed.
- **[LevelDB](https://github.com/google/leveldb), [RocksDB](https://rocksdb.org), and [Pebble](https://github.com/cockroachdb/pebble)** — Prefix-compressed SSTable data blocks with restart points (`engine/block.blood`), merge operators (`apply` and `combine`), compaction filters (`keep`), and the reference engine in [`compare/`](compare).
- **[Apache Parquet](https://parquet.apache.org)** — Split-block 256-bit (32-byte) Bloom filter layout (`engine/filter.blood`, following Putze, Sanders, and Singler, *Cache-, Hash- and Space-Efficient Bloom Filters*).
- **[Restate](https://restate.dev)** — Workload modeled in [`compare/`](compare) for benchmarking (no endorsement or adoption implied), including merge operators, transactions, and 24-partition contention.
- **[Delos](https://www.usenix.org/conference/osdi20/presentation/balakrishnan)** (among twelve log-backed systems examined in [`docs/SURVEY.md`](docs/SURVEY.md), including YugabyteDB, TiKV, Dragonboat, etcd, Zeebe, Kafka Streams, and CockroachDB) — Log-first local stores without a separate WAL, used to check `xf`'s caller contract.

## Papers and primitives

- **Rebello, Patel, Alagappan, Arpaci-Dusseau, and Arpaci-Dusseau** — *"Can Applications Recover from fsync Failures?"* (USENIX ATC 2020) — Direct basis for [`docs/FAULTS.md`](docs/FAULTS.md) Rules 2–4: Linux page-cache amnesia after a failed `fsync`, never retrying a failed or interrupted `fsync`, and rewriting and re-syncing manifests on open.
- **Yang, Zhang, Qiu, Yue, and Rashmi** — *"FIFO Queues are All You Need for Cache Eviction"* (SOSP 2023, **S3-FIFO**) — The block-cache eviction policy in [`engine/cache.blood`](engine/cache.blood).
- **[LZ4](https://github.com/lz4/lz4)** (Yann Collet) — Block compression format implemented in [`engine/compress.blood`](engine/compress.blood).
- **[BLAKE3](https://github.com/BLAKE3-team/BLAKE3)** — Content hash (`ContentId`) used for table names, block checks, O(1) replica comparison, and incremental exports.

## Books

- **John Ousterhout**, *A Philosophy of Software Design* — Deep modules, information hiding, pulling complexity down, defining errors out of existence, "design it twice", and writing interface comments before code ([`docs/STYLE.md`](docs/STYLE.md)).
- **Gerard Holzmann**, *The Power of 10: Rules for Developing Safety-Critical Code* (NASA JPL) — No recursion, fixed loop bounds, and keeping assertions active in production builds.
- **William Strunk Jr. and E. B. White**, *The Elements of Style*, and **Stephen King**, *On Writing* — Plain, active, direct prose rules in [`docs/STYLE.md#prose-clarity`](docs/STYLE.md#prose-clarity).

## Language, proof, and fault tools

- **[Blood](https://github.com/anomalyco/blood)** — Provides `caps: []` determinism, `linear` capabilities (`DiskPermit`), effect layers (`SyncOnce`, `MemoryOnly`), `@budget`, `blood profile --alloc`, and in-language `pkg/verify` checking.
- **[Lean 4](https://lean-lang.org)** — Machine-checked compaction backlog and per-record work proofs ([`proof/budget.lean`](proof/budget.lean)).
- **[LazyFS](https://github.com/dsrhaslab/lazyfs)** (INESC TEC / HASLab) and **Linux Device Mapper (`dm-log-writes`, `dm-flakey`)** — Real filesystem crash-replay, torn-sector, and `fsync` `EIO` testing ([`trial/`](trial)).
