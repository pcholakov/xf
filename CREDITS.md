# Credits and Prior Art

Very few ideas in `xf` are invented from scratch. Almost every design choice stands on the shoulders of systems engineers, researchers, and open-source projects whose work proved these patterns in production.

## Direct Craft Influences

- **Joran Greef and [TigerBeetle](https://tigerbeetle.com)** — The single biggest influence on `xf`'s architecture and discipline: deterministic LSM compaction producing byte-identical replicas, odd/even cycle pacing, deterministic simulation, and [TigerStyle](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md) (70-line functions, paired release-mode assertions, explicit bounds, no recursion, and prioritizing safety and predictability over convenience).
- **Martin Thompson and [Aeron](https://aeron.io) / Mechanical Sympathy** — Hardware cache-line awareness, single-writer design, in-place decoding over byte buffers, bounded worker duty cycles separated from idling, always-on wait-free counters, monotonic clocks, and measuring tail latency without coordinated omission (alongside Gil Tene's [HdrHistogram](https://hdrhistogram.org)).
- **Kyle Kingsbury and [Jepsen](https://jepsen.io)** — Adversarial nemesis-style fault injection (`Nemesis` in `disk/tests/simulation_tests.blood`), linearizable history checking, and the habit of testing durability and consistency claims against real crashes and failing filesystems rather than taking them on faith.
- **The Amazon Principal Engineering community and AWS operational practices** — Working backwards from failure modes and 3 a.m. operability: loud failure over silent overload, hard resource bounds, predictable steady-state performance over bursty peaks, and designing systems that operators can size and reason about (as captured publicly in the [Amazon Builders' Library](https://aws.amazon.com/builders-library/)).

## Storage Engines and Distributed Systems

- **[FoundationDB](https://www.foundationdb.org)** — Seeded single-thread deterministic simulation and fault injection (`disk/tests/simulation_tests.blood`, `disk/tests/turns_tests.blood`), separating pure state-machine logic from swappable disk and lock services so rare concurrency and crash bugs replay from one seed.
- **[LevelDB](https://github.com/google/leveldb), [RocksDB](https://rocksdb.org), and [Pebble](https://github.com/cockroachdb/pebble)** — Prefix-compressed SSTable data blocks with restart points (`engine/block.blood`), merge operators (`apply` and `combine`), compaction filters (`keep`), and the reference engine in [`compare/`](compare).
- **[Apache Parquet](https://parquet.apache.org)** — Split-block 256-bit (32-byte) Bloom filter layout (`engine/filter.blood`, following Putze, Sanders, and Singler, *Cache-, Hash- and Space-Efficient Bloom Filters*).
- **[Restate](https://restate.dev)** — Reference workload calibration (`compare/`, used purely for realistic benchmarking with no endorsement or adoption implied), merge-operator and transaction patterns, and multi-partition contention scenarios.
- **[Delos](https://www.usenix.org/conference/osdi20/presentation/balakrishnan)** (and the other log-backed systems examined in [`docs/SURVEY.md`](docs/SURVEY.md): YugabyteDB, TiKV, Dragonboat, etcd, Zeebe, Kafka Streams, and CockroachDB) — Log-first, WAL-less local storage contracts and cross-system design calibration.

## Research Papers and Primitives

- **Rebello, Patel, Alagappan, Arpaci-Dusseau, and Arpaci-Dusseau** — *"Can Applications Recover from fsync Failures?"* (USENIX ATC 2020) — Direct basis for [`docs/FAULTS.md`](docs/FAULTS.md) Rules 2–4: Linux page-cache amnesia after a failed `fsync`, never retrying a failed or interrupted `fsync`, and rewriting and re-syncing manifests on open.
- **Yang, Zhang, Qiu, Yue, and Rashmi** — *"FIFO Queues are All You Need for Cache Eviction"* (SOSP 2023, **S3-FIFO**) — Exact block-cache eviction policy implemented in [`engine/cache.blood`](engine/cache.blood).
- **[LZ4](https://github.com/lz4/lz4)** (Yann Collet) — Canonical in-engine block compression format (`engine/compress.blood`).
- **[BLAKE3](https://github.com/BLAKE3-team/BLAKE3)** — Cryptographic content addressing (`ContentId`) for tail-hashed table names, per-block integrity, O(1) replica comparison, and incremental exports.

## Engineering and Writing Books

- **John Ousterhout**, *A Philosophy of Software Design* — Deep modules, information hiding, pulling complexity down, defining errors out of existence, "design it twice", and writing interface comments before code ([`docs/STYLE.md`](docs/STYLE.md)).
- **Gerard Holzmann**, *The Power of 10: Rules for Developing Safety-Critical Code* (NASA JPL) — No recursion, fixed loop bounds, and keeping assertions active in production builds.
- **William Strunk Jr. and E. B. White**, *The Elements of Style*, and **Stephen King**, *On Writing* — Plain, active, direct prose rules in [`docs/STYLE.md#prose-clarity`](docs/STYLE.md#prose-clarity).

## Language, Verification, and Fault-Injection Tools

- **[Blood](https://github.com/anomalyco/blood)** — Makes `caps: []` determinism, `linear` capabilities (`DiskPermit`), surgical effect layers (`SyncOnce`, `MemoryOnly`), `@budget`, `blood profile --alloc`, and in-language `pkg/verify` model refinement possible.
- **[Lean 4](https://lean-lang.org)** — Machine-checked compaction backlog and per-record work proofs ([`proof/budget.lean`](proof/budget.lean)).
- **[LazyFS](https://github.com/dsrhaslab/lazyfs)** (INESC TEC / HASLab) and **Linux Device Mapper (`dm-log-writes`, `dm-flakey`)** — Real filesystem crash-replay, torn-sector, and `fsync` `EIO` testing ([`trial/`](trial)).
