# `xf`

An embedded, ordered key-value store for distributed databases and replicated systems that already
have a log. It puts correctness and predictability first. Written in
[Blood](https://github.com/anomalyco/blood), with a C interface and a Rust crate that lends reads
and scans directly from Blood memory without copying.

[Paper](docs/PAPER.md) · [Integration Contract](docs/INTEGRATING.md) · [Benchmarks](site/bench.html) · [Interactive Demos](site/index.html)

- **Replicas build identical bytes and one root hash.** Each finished cycle flushes immutable
  tables and writes a short manifest naming them by content hash. The manifest's BLAKE3 hash is
  the root hash: replicas applying the same log with the same configuration and operators reach
  the same root hash.
- **Compaction runs on a deterministic schedule.** Writes collect in memory until a cycle ends
  (by byte limit, record count, or a checkpoint record). Small compaction slices follow the log,
  within a logical work bound [proved in Lean 4](proof/budget.lean) (a slow disk can still delay
  writes).
- **Your log is the only one.** `xf` has no separate write-ahead log. Feed it ordered records from
  your own log; after a crash, replay every record after `progress.durable`.
- **Exports copy only missing tables.** Bootstrapping another node copies only the tables the
  destination lacks, and the receiver verifies every byte against a trusted root hash.

This is an experiment (`v0.0.7`). The interface and on-disk files change without notice.

## Try it

It takes Linux (x86-64 with `clang` 16+ or ARM64 with `clang` 18+), Git, Rust, and the version of
[Blood](https://github.com/anomalyco/blood) pinned in [`workspace.blood`](workspace.blood):

```sh
git clone https://github.com/pcholakov/xf && cd xf
curl -fsSL https://github.com/anomalyco/blood/raw/HEAD/tools/install/install.sh -o /tmp/blood.sh
sh /tmp/blood.sh --version "$(sed -n 's/.*toolchain: "\([^"]*\)".*/\1/p' workspace.blood)"
export PATH="$HOME/.blood/bin:$PATH"

(cd rust && cargo run --release --example words)  # run the Rust embedding example
```

Pass `--no-default` to the installer and set `BLOOD_TOOLCHAIN` if you want to keep another Blood
version as default. To run the full Blood test, model, and simulation suite (~10 minutes the first
time, silent until completion):

```sh
blood pkg fetch && blood test .
```

## Performance snapshot

Measured on an AWS `m9gd.2xlarge` (Graviton5, 7 usable vCPUs, local NVMe ext4, Blood `0.0.30`) on
pre-release build `dc4a3a9`, replaying a [Restate](https://restate.dev)-modeled partition workload
(no endorsement implied) beside RocksDB `11.14.0` (single run per row, identical read and content
digests):

| 1 Store (1 GiB cgroup, 2M records) | `xf` | RocksDB |
|---|---:|---:|
| Throughput (rec/s) | **44,860** | 30,093 |
| CPU seconds after fill | **64.5** | 122.6 |
| Settled write amplification / disk reads after fill | **3.72× / 1,510 MiB** | 5.45× / 8,430 MiB |
| Transaction p99 / p99.9 / max (ms) | **0.39** / 0.87 / 3.10 | 0.44 / **0.69 / 2.42** |
| Peak RSS / post-run settle time | **185 MiB / 0.0 s** | 235 MiB / 10.5 s |

- **24 aligned partitions (`Config::staggered`, 2 paired A-B-B-A runs):** Offsetting each
  partition's first cycle cut arrival-to-commit p99.9 from `27.8 / 23.1 ms` to `1.93 / 1.02 ms`
  (14–23× paired) and flattened busiest-second NVMe writes from `1,228 / 1,412 MB/s` to
  `131 / 136 MB/s`.
- **Trade-offs:** `xf` has higher single-store maximum waits (3.10 vs. 2.42 ms unpaced; 3.26 vs.
  1.49 ms paced), larger on-disk files (1,081 vs. 787 MiB), and slower forced-checkpoint bulk
  inserts (`317k` random / `727k` sequential keys/s vs. RocksDB `11.8.1` `820k / 1.95M` in
  `kv-bench`) because early checkpoints compact synchronously for deterministic roots. See the
  [Paper](docs/PAPER.md#8-evaluation), [Benchmarks](site/bench.html), and
  [compare/FINDINGS.md](compare/FINDINGS.md) for methodology, 24-store tables, and four-engine
  comparisons.

## Before embedding

Read [INTEGRATING.md](docs/INTEGRATING.md) for the six caller duties and full error matrix:

- **Share memory across stores with `Env`.** By default each store reserves 67 MiB of 1 MiB
  memtable slabs; `EnvConfig.shared_memtables` pools slabs across stores with retryable
  `MemoryFull` ([Bounded memory](docs/STATIC_MEMORY.md)).
- **Stagger partitions sharing one disk.** Create each partition with
  `Config::default().staggered(partition, total)` using the same pair on every replica, or aligned
  cycles flush in lockstep.
- **Format versions are strict.** Opening a store or export from an incompatible format fails
  loudly; all replicas of a partition must run compatible versions and configurations.

**Durability status:** The tagged `v0.0.7` release passed the accelerated two-replica release soak
(433,229 records, all 8,683 common roots equal, 0 orphan files; plus 452 multi-store crash cases
with 544 kills and 126,235 matched roots). No release has completed a 24-hour soak with more data
than RAM yet ([FAULTS.md](docs/FAULTS.md)).

## Find your way

| what to read | |
|---|---|
| [Paper](docs/PAPER.md) | Start here: design, determinism, Lean 4 proof, memory budgets, fault tests, and evaluation. |
| [Integrating](docs/INTEGRATING.md) | One-page caller contract: the six duties, recovery recipe, and error matrix. |
| [Rust Tutorial](docs/TUTORIAL.md) | Five-step Rust walkthrough from LSN replay to scans, merge operators, and live exports. |
| [Blood Tutorial](docs/BLOOD_TUTORIAL.md) | Five-step Blood walkthrough: pure engine, disk recovery, linear snapshots, loans, and exports. |
| [Bounded memory](docs/STATIC_MEMORY.md) | How `Env` budgets accounted engine memory (memtables, cache, snapshots, metadata) and what stays outside it. |
| [Faults](docs/FAULTS.md) | Ten store durability rules, seven export/import rules, and Linux `fsync` crash tests. |
| [C API](docs/C_API.md) | Handles, status codes, host callbacks, and lent-byte lifetimes. |
| [Architecture](docs/ARCHITECTURE.md) | Package boundaries, 21 dependency layers, and write, read, loan, and export paths. |
| [`site/`](site) | Project site, [performance comparison](site/bench.html), and interactive pacing, memory, and crash demos. |
| [Design](docs/DESIGN.md) · [Survey](docs/SURVEY.md) · [Goals](docs/GOALS.md) · [Style](docs/STYLE.md) · [Toolchain](docs/TOOLCHAIN.md) · [Tenants](docs/TENANTS.md) | Full design notes, system fit survey, scorecard, and engineering rules. |

| the store &amp; checks | |
|---|---|
| [`engine/`](engine) | Pure state machine (`caps: []`): memtables, pacing, compaction, manifests, root hashes ([map](engine/README.md)). |
| [`disk/`](disk) | Crash-safe persistence: locking, publish order, recovery, live exports ([map](disk/README.md)). |
| [`embed/`](embed) · [`rust/`](rust) | C ABI ([map](embed/README.md)) and zero-copy Rust crate. |
| [`proof/`](proof) · [`trial/`](trial) · [`compare/`](compare) · [`gate/`](gate) | Lean 4 backlog proof, real-disk crash/soak trials, RocksDB replay harness, and automated commit/push gates. |

To work on it, read [AGENTS.md](AGENTS.md) first, whether or not you are one.

[Apache 2.0](LICENSE) · [Credits &amp; Prior Art](CREDITS.md)
