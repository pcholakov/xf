# `xf`

An embedded, ordered key-value store for distributed databases and replicated systems that already
have a log. It puts correctness and predictability first. Written in
[Blood](https://github.com/anomalyco/blood), with a C interface and a Rust crate. Snapshots and
scans lend Rust the bytes that they find, so nothing is copied on the way from Blood to Rust.

- **Replicas build identical bytes and one root hash.** Each finished cycle flushes immutable
  tables and writes a short manifest naming them by content hash. The manifest's BLAKE3 hash is
  the root hash: replicas applying the same log with the same configuration and operators reach
  the same root hash.
- **Compaction runs on a deterministic schedule.** Writes stay in memory until a cycle ends
  (by byte limit, record count, or a checkpoint record). Small compaction slices follow the log,
  within a work bound [proved](proof/budget.lean) to keep up.
- **Your log is the only one.** `xf` has no separate write-ahead log. You feed it ordered records
  from your own log; after a crash, you replay every record after the last durable root
  (`lsn_durable`).
- **Exports are small, verified copies.** Bootstrapping another node copies only the tables the
  destination lacks, and the receiver verifies every byte against a trusted root hash.

This is an experiment. The interface and the files change without notice.

## Try it

It takes Linux (x86-64 with `clang` 16 or newer, or ARM64 with `clang` 18 or newer), Git, Rust,
and the version of [Blood](https://github.com/anomalyco/blood) that
[`workspace.blood`](workspace.blood) names. Newer versions of Blood may refuse this repository, so
install that one:

```sh
git clone https://github.com/pcholakov/xf && cd xf
curl -fsSL https://github.com/anomalyco/blood/raw/HEAD/tools/install/install.sh -o /tmp/blood.sh
sh /tmp/blood.sh --version "$(sed -n 's/.*toolchain: "\([^"]*\)".*/\1/p' workspace.blood)"
export PATH="$HOME/.blood/bin:$PATH"
```

This also makes it your default Blood. To keep another one, add `--no-default`, and set
`BLOOD_TOOLCHAIN` to this version when you build `xf` or a program that uses it. Then:

```sh
(cd rust && cargo run --release --example words)  # run the Rust embedding example
blood pkg fetch                                   # get the package that only the tests use
blood test .                                      # run all Blood tests, models, and fault simulations
```

The tests take about ten minutes the first time, and print nothing until they are done.

## How fast is it

On an AWS `m9gd.2xlarge` (Graviton5 / ARM Neoverse-V3, 7 usable vCPUs, local NVMe ext4, Blood
`0.0.30`, `XFM8`/`XFT5`), replaying the [Restate](https://restate.dev)-modeled partition workload
(no endorsement implied) beside RocksDB 11.14.0 (`dc4a3a9`, 1 GiB cgroup for 1 store, 13 GiB for
24 stores with halved `retained=100k`):

| | `xf`, 1 store (2M rec) | RocksDB, 1 store | `xf`, 24 stores (24k/s, 100k ret.) | RocksDB split, 24 stores |
|---|---|---|---|---|
| records a second | **44,860** | 30,093 | 24,000 | 23,999 |
| CPU seconds after filling | **64.5** | 122.6 | **226** | 290 |
| written for each byte received, settled | **3.72** | 5.45 | **3.41** | 4.33 |
| disk reads after filling, MiB | **1,510** | 8,430 | 4,020 | **3,256** |
| memory of the process at most, MiB | **185** | 235 | **2,640** | 3,062 |
| seconds to settle afterwards | **0.0** | 10.5 | **0.0** | 19.4 |
| p99 / p99.9 / worst, ms | **0.39** / 0.87 / 3.10 *(tx)* | 0.44 / **0.69 / 2.42** *(tx)* | 0.48 / **1.87 / 16.8** *(wait)* | **0.41** / 2.03 / 25.4 *(wait)* |

- **One store beats RocksDB by 49% on throughput with 47% less CPU after fill** and 5.6× fewer disk
  reads. At 4,000 rec/s paced, arrival-to-commit p99 / p99.9 is `0.28 / 0.46 ms` vs `0.39 / 0.51 ms`.
- **`Config::staggered(i, 24)` cuts aligned 24-store tail latency 14–23× in paired A-B-B-A runs**
  (`stagger=0`, via a local harness patch `XF_STAGGER_OF=24`): arrival-to-commit p99 drops
  `4.72 / 2.36` → `0.48 / 0.39 ms` (6–10× paired), p99.9 drops `27.8 / 23.1` → `1.93 / 1.02 ms`,
  and the busiest write second drops `1,228 / 1,412` → `131 / 136 MB/s` (~10× flatter).
- **Four-engine microbenchmark (`kv-bench`, `aed53f6` on the same NVMe, median of 3 runs, 14/14
  matching phase digests):** `xf` leads RocksDB `11.8.1` (crate `0.25.0`) and fjall `3.1.13` on
  `cached-get/1T` (`921k/s`, +36% vs RocksDB), `cached-get/8T` (`6.48M/s`, +23%), and `scan-full`
  (`9.75M pairs/s`, +23%), and has the lowest `missing-get/8T` p99 (`0.55 µs` at `12.75M/s`, fewest
  disk reads `45.6 MiB`) and lowest RSS on cold/missing/mixed runs (`59–92 MiB`). On forced early
  checkpoints every 10k batches, `xf` trails on bulk inserts (`317k` random / `727k` sequential
  keys/s vs RocksDB `820k / 1.95M`) because early checkpoints compact synchronously for
  deterministic roots. See [site/bench.html](site/bench.html) and [compare/FINDINGS.md](compare/FINDINGS.md).

**Historical x86-64 cohorts** (do not compare across machines/disks): on an AWS `i7i.4xlarge`
(`09c47fe`, Blood `0.0.22`, before `Env` and 64 MiB L1):

| | `xf`, NVMe | RocksDB, NVMe | `xf`, EBS | RocksDB, EBS |
|---|---|---|---|---|
| one store, records a second | 20,000 | 18,200 | 11,300 | 9,100 |
| CPU seconds for that | 492 | 714 | 533 | 771 |
| written for each byte received | 4.3 | 5.8 | 4.3 | 6.4 |
| 24 stores, records a second | 206,000 | 196,000 | 91,000 | 164,000 |
| filling one store, seconds | 122 | 66 | 174 | 71 |
| 99.9% wait at 1,000 records a second | 1.4 ms | 1.1 ms | 4.7 ms | 3.5 ms |

- **Once filled, one store does more with less:** it is ahead on both disks, with 31% less CPU time,
  and reads a third as much from the disk.
- **Later versions are faster than these runs.** 0.0.1 added a newer memtable, and scans that ask the
  disk for more at once. In shorter runs of `xf` alone, the two together did [13% more records a
  second on NVMe and 38% on EBS](compare/FINDINGS.md#scans-from-disk), with a fifth less memory.
- **24 of these stores took 6.2 GiB,** and RocksDB, with a database for each, 3.1. On EBS that memory
  is missing for Linux's cache of files. Since 0.0.2, stores can share a cache: see below.

Each figure in this table is one run of `xf` at `09c47fe`, compiled by Blood 0.0.22. Versions
0.0.1 and 0.0.2 use Blood 0.0.23, which took 3.5% longer on a store that fits in memory. Later ones
use 0.0.28 or 0.0.30, and [we have not repeated these runs with them](docs/TOOLCHAIN.md#blessed-tools). The
[findings](compare/FINDINGS.md) have the rest, also for a store larger than memory.

**0.0.3 writes 19% less than 0.0.2, and one store is faster.** We measured `a91f37b`, which has the
engine of 0.0.3 without its last fix, on another machine, with 16 cores and a faster EBS volume. Do
not compare these figures with those above. The runs of `xf` before it are of `4b6e164`, shortly
before 0.0.2. We have not measured 0.0.4 through 0.0.7 on that EBS volume:

| | `xf`, `a91f37b` | `xf`, `4b6e164` | RocksDB |
|---|---|---|---|
| one store, 2,000,000 records, records a second | 33,601 | 25,353 | 14,119 |
| CPU seconds for that, after filling | 54.0 | 64.5 | 105.5 |
| written for each byte received, settled | 3.70 | 4.56 | 6.33 |
| filling one store, seconds | 66 | 83 | 50 |
| 99.9% wait at 4,000 records a second | 1.31 ms | 2.36 ms | 51.38 ms |
| 24 stores at 24,000 records a second, memory at most | 2,838 MiB | 2,876 MiB | 3,233 MiB |
| filling those 24 stores, seconds | 499 | 605 | 305 |
| 99% wait in that run of 24 stores | 1.18 ms | 0.77 ms | 0.28 ms |
| 99.9% wait in that run | 1.93 ms | 1.28 ms | 0.37 ms |

*Settled* also counts the compaction that a store finishes after the last record.

Each figure is from one run. Other programs used 2.7 cores during the run of `4b6e164` with 2,000,000
records, so part of that gain may be noise.

- **Level 1 is half as large by default,** 64 MiB and not 128, so each cycle rewrites less.
- **24 stores at a fixed rate now fill sooner, but the slowest 1% of records wait longer.** After
  filling, the stores read 2.6 times as much from the disk. The [cause is not known
  yet](compare/FINDINGS.md#24-stores-at-a-fixed-rate-a91f37b): earlier compaction into level 3
  and page-cache pressure are untested hypotheses, pending controlled reruns.
- **Many stores can share one pool of memtables.** By default, each store reserves 67 MiB in its `Env`,
  the memory budget that stores share. With `EnvConfig.shared_memtables` they reserve nothing, so more
  stores with large records fit. `apply` can then refuse a record with `MemoryFull`, and the caller
  applies it again later. `Store.memtable_bytes` shows what a store holds, and
  `Store.trim_free_slabs` gives back what it keeps for its next memtable. See [Bounded memory](docs/STATIC_MEMORY.md#23-memtables-that-stores-share).
- **An idle store can delete its old files.** A call of `publish` with nothing new to publish
  deletes the files that are queued, unless another thread is changing files.
- **Stores of 0.0.5 and before cannot be opened.** `xf` now writes formats `XFM8` and `XFT5`, and
  refuses stores and exports of any other. Filters take 12.8 bits for each key instead of 10, so
  fewer reads go to disk in vain, and a manifest says where its first cycle starts. Roots differ for
  the same log. All replicas of a store must run versions with the same formats.
- **Stores that share a disk can take turns to write.** Create each with
  `Config::default().staggered(partition, partitions)`, or their cycles all end at the same time. See
  [INTEGRATING.md](docs/INTEGRATING.md#many-stores-on-one-disk).
- **A store that reaches a new level no longer does extra compaction.** The first table there made the
  levels above it shrink too far. The figures above are from before this fix.

**At full speed, 24 stores of RocksDB did more than those of `xf`.** We have only measured that at
`00b32c7`, before 0.0.2, when level 1 had 128 MiB:

| | `xf`, `00b32c7` | RocksDB |
|---|---|---|
| 24 stores at full speed, records a second | 129,411 | 309,207 |
| the same, with the compaction that is then left | 129,411 | 203,700 |
| written for each byte received, settled | 4.57 | 2.76 |
| memory at most | 3,149 MiB | 3,235 MiB |
| CPU seconds for that, after filling | 885 | 922 |

RocksDB did 1.57 times as many records a second, with the 40 seconds counted that it then needed to
finish its compaction. Both engines moved about as much as this disk allows.

**Not measured yet:** 24 stores at full speed at `a91f37b`, `shared_memtables`, and the full comparison
on NVMe at `4b6e164` or later. The [findings](compare/FINDINGS.md#003-with-a-smaller-level-1) have the
rest.

The store also lasts. On 2027-01-01, a 6-hour LazyFS power-cut disk soak (`487f668`, 1/64 scale,
2 GiB cgroup, `judge=0` so performance limits were not judged) passed across 1,560,516 records,
31,860 roots (25,271 equal in both replicas), and 758 simulated power cuts on replica `b` with zero
errors. Earlier, two 24-hour soaks ran two 78 GiB replicas in 16 GiB of memory (before `Env`, slab
memtables, and packed indexes): `a8d1c93` applied 50.8 million records through 93 kills and 108
simulated power cuts with all 15,083 common roots equal, and `721945b` applied 48.7 million through
94 kills with all 13,747 common roots equal ([how](docs/FAULTS.md)). Each release through 0.0.7
passed the accelerated [release soak](trial/soak/README.md). No release has had a 24-hour soak yet.

## Find your way

| the store | |
|---|---|
| [`engine/`](engine) | The pure state machine: applies log records, compacts, and computes manifests and root hashes in memory. No clock and no I/O of its own. See its [map](engine/README.md). |
| [`disk/`](disk) | Persists the engine to disk: files, locking, crash-safe publishing, recovery, and live exports. See its [map](disk/README.md). |
| [`embed/`](embed) | The C interface that other languages call. See its [map](embed/README.md) and [reference](docs/C_API.md). |
| [`rust/`](rust) | The crate for Rust programs. |

| how we check it | |
|---|---|
| [`engine/tests/`](engine/tests), [`disk/tests/`](disk/tests) | Models, simulation, fuzzing and faulty disks. The tests of a single file are beside it. |
| [`proof/`](proof) | The proof, in Lean, that compaction keeps up. |
| [`trial/`](trial) | Runs on real disks: crashes, failing syncs, exports, and a soak that lasts a day. |
| [`compare/`](compare) | Benchmarks beside RocksDB on a recorded workload, and [what we learned](compare/FINDINGS.md). |
| [`gate/`](gate) | The rules for the source and for commits. Git runs quick checks before each commit, and all tests before each push. |

| what to read | |
|---|---|
| [Paper](docs/PAPER.md) | Start here: design, determinism, Lean proof, fault tests, automated gates, and benchmarks. |
| [Blood Tutorial](docs/BLOOD_TUTORIAL.md) | Five-step Blood walkthrough: pure engine, disk recovery, linear snapshots, merge operators, loans, and exports. |
| [Rust Tutorial](docs/TUTORIAL.md) | Five-step Rust walkthrough from LSN replay to scans, merge operators, and live exports. |
| [Architecture](docs/ARCHITECTURE.md) | Package boundaries, the 21 dependency layers, and how writes, reads, loans, and exports move through the code. |
| [Integrating](docs/INTEGRATING.md) | One-page caller contract: the six duties, recovery recipe, and error matrix. |
| [Goals](docs/GOALS.md) | Current scorecard, subsystem targets, measurement commands, and milestone order. |
| [Design](docs/DESIGN.md) | Full design note: alternatives rejected, sizing math, assurance table, and milestones. |
| [Survey](docs/SURVEY.md) | How `xf` fits twelve log-backed systems, and where it does not. |
| [Faults](docs/FAULTS.md) | What the store promises about files, and how we test that. |
| [C API](docs/C_API.md) | Handles, status codes, host callbacks, and how long lent bytes stay valid. |
| [Tenants](docs/TENANTS.md) | How tenants and large values could come later. |
| [Bounded memory](docs/STATIC_MEMORY.md) | How `Env` bounds node memory: fixed 1 MiB slabs, shared cache and pools, typed failures, what is built, and the one optional step that is left. |
| [Style](docs/STYLE.md) | How we design, write, verify and review. |
| [Toolchain](docs/TOOLCHAIN.md) | The tools, and how each rule of the style is written in Blood. |
| [`site/`](site) | GitHub Pages site, performance comparison ([`bench.html`](site/bench.html)), and interactive demos (compaction pacing, bounded/preallocated memory, and `fsync` crash stepper). |

To work on it, read [AGENTS.md](AGENTS.md) first, whether or not you are one.

[Apache 2.0](LICENSE) · [Credits & Prior Art](CREDITS.md)
