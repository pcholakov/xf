# `xf`

An embedded, ordered key-value store for distributed databases and replicated systems that already
have a log. It puts correctness and predictability first. Written in
[Blood](https://github.com/anomalyco/blood), with a C interface and a zero-copy Rust crate.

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

It takes Linux on x86-64, Git, Rust, `clang` 16 or newer, and the version of
[Blood](https://github.com/anomalyco/blood) that [`workspace.blood`](workspace.blood) names. Newer
versions of Blood may refuse this repository, so install that one:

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

We replayed a recorded workload on `xf` and on RocksDB 11.14.0, on an AWS `i7i.4xlarge`. The
reference workload is modeled on [Restate](https://restate.dev)'s partition store, no endorsement
implied.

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
  is missing for Linux's cache of files. 0.0.2 changes this: see below.

Each figure in this table is one run of `xf` at `09c47fe`, compiled by Blood 0.0.22. Versions 0.0.1
and 0.0.2 use Blood 0.0.23, which took 3.5% longer on a store that fits in memory. The
[findings](compare/FINDINGS.md) have the rest, also for a store larger than memory.

**In 0.0.2, one store is faster, and many stores can share one memory budget.** We measured two commits
shortly before it, on another machine, with 16 cores and a faster EBS volume. The runs at full speed
with 24 stores are of `00b32c7`, and the others of `4b6e164`. Do not compare these figures with those
above:

| | `xf` | RocksDB |
|---|---|---|
| one store, 2,000,000 records, records a second | 25,353 | 14,119 |
| CPU seconds for that, after filling | 64.5 | 105.5 |
| filling one store, seconds | 83 | 50 |
| 99.9% wait at 4,000 records a second | 2.36 ms | 51.38 ms |
| 24 stores at 24,000 records a second, memory at most | 2,876 MiB | 3,233 MiB |
| 99.9% wait in that run of 24 stores | 1.28 ms | 0.37 ms |
| 24 stores at full speed, records a second | 129,411 | 309,207 |
| the same, with the compaction that is then left | 129,411 | 203,700 |
| memory at most in that run | 3,149 MiB | 3,235 MiB |
| CPU seconds for that, after filling | 885 | 922 |

- **One store does 32% more records a second** than at `752be7c`, the commit before these changes:
  26,364, from 19,948, over 400,000 records.
- **At full speed, 24 stores of RocksDB do more:** 1.57 times as many records a second, with the 40
  seconds counted that it then needs to finish its compaction. Both engines moved about as much as
  this disk allows. `xf` writes 4.6 bytes for each byte received there, and RocksDB 2.8.
- **An `Env` is the memory budget that stores share.** By default, each store reserves 67 MiB for its
  memtables. It was 139 MiB before format `XFM6`. See [Bounded memory](docs/STATIC_MEMORY.md).
- **The files have new formats, `XFM6` and `XFT4`.** 0.0.1 and 0.0.2 cannot open each other's stores.
- **`Reader::get` usually needs no snapshot if the answer is in memory.** That saves 26% of the time for
  a cached block, and 33% for a memtable. A key with more versions than fit in one slice still needs a
  snapshot, so that read can fail with `TooBusy` or `SnapshotTooOld`.
- **Not measured yet:** the full comparison on NVMe at `4b6e164` or later. The
  [findings](compare/FINDINGS.md#002-on-a-faster-ebs-volume) have the rest.

The store also lasts. For 24 hours, two replicas of 78 GiB, with 16 GiB of memory for both, each took 50.8
million records through 93 kills and 108 simulated power cuts. All 15,083 roots that both had were
equal ([how](docs/FAULTS.md)). That was `a8d1c93`, before the new memtable, the faster scans and the
new table indexes in memory. None of them changes the files, and 0.0.1 passed a 16-minute
[soak](trial/soak/README.md) at 1/64 of the size. 0.0.2 has not had a 24-hour soak yet.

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
| [Rust Tutorial](docs/TUTORIAL.md) | Five-step Rust walkthrough from LSN replay to zero-copy scans, merge operators, and live exports. |
| [Architecture](docs/ARCHITECTURE.md) | Package boundaries, the 20 dependency layers, and how writes, reads, loans, and exports move through the code. |
| [Integrating](docs/INTEGRATING.md) | One-page caller contract: the six duties, recovery recipe, and error matrix. |
| [Goals](docs/GOALS.md) | Current scorecard, subsystem targets, measurement commands, and milestone order. |
| [Design](docs/DESIGN.md) | Full design note: alternatives rejected, sizing math, assurance table, and milestones. |
| [Survey](docs/SURVEY.md) | How `xf` fits twelve log-backed systems, and where it does not. |
| [Faults](docs/FAULTS.md) | What the store promises about files, and how we test that. |
| [C API](docs/C_API.md) | Handles, status codes, host callbacks, and zero-copy lending rules. |
| [Tenants](docs/TENANTS.md) | How tenants and large values could come later. |
| [Bounded memory](docs/STATIC_MEMORY.md) | How `Env` bounds node memory: fixed 1 MiB slabs, shared cache and pools, typed failures, what is built, and the one optional step that is left. |
| [Style](docs/STYLE.md) | How we design, write, verify and review. |
| [Toolchain](docs/TOOLCHAIN.md) | The tools, and how each rule of the style is written in Blood. |
| [`site/`](site) | GitHub Pages site and interactive demos (compaction pacing explorer and `fsync` crash stepper). |

To work on it, read [AGENTS.md](AGENTS.md) first, whether or not you are one.

[Apache 2.0](LICENSE) · [Credits & Prior Art](CREDITS.md)
