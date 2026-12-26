# `xf`

An embedded, ordered key-value store built for **distributed databases and replicated systems** that
already have a log. It places **correctness and predictability above all else**. It is written in
[Blood](https://github.com/anomalyco/blood), and has a zero-copy crate for Rust.

- **Replicas build identical bytes and one root hash.** Each finished cycle flushes immutable
  tables and writes a short **manifest** naming them by content hash. That manifest's BLAKE3 hash
  is the **root hash**: replicas applying the same log with the same configuration and operator
  implementations reach the exact same root hash.
- **Compaction runs on a deterministic schedule.** Writes buffer in memory until a **cycle** ends
  (by byte limit, record count, or an explicit **checkpoint** record). Compaction runs in small
  slices driven only by the log, within a work bound [proved](proof/budget.lean) to keep up.
- **Your log is the only one.** `xf` has no separate write-ahead log. You feed it ordered records
  from your own log; after a crash, you replay every record after the last durable checkpoint.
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
| [`trial/`](trial) | Runs on real disks: crashes, failing syncs, exports, and a soak of several days. |
| [`compare/`](compare) | Benchmarks beside RocksDB on a recorded Restate workload, and [what we learned](compare/FINDINGS.md). |
| [`gate/`](gate) | The rules for the source and for commits. It runs before each commit and push. |

| what to read | |
|---|---|
| [Paper](docs/PAPER.md) | Concise overview for systems engineers: design, determinism, Lean proof, fault ladder, engineering ratchets, and benchmarks. **Start here.** |
| [Blood Tutorial](docs/BLOOD_TUTORIAL.md) | Five-step Blood walkthrough: pure engine, disk recovery, linear snapshots, merge operators, loans, and exports. |
| [Rust Tutorial](docs/TUTORIAL.md) | Five-step Rust walkthrough from LSN replay to zero-copy scans, merge operators, and live exports. |
| [Architecture](docs/ARCHITECTURE.md) | Package boundaries, the 18-layer dependency DAG, and write/read/loan/export data flows. |
| [Integrating](docs/INTEGRATING.md) | One-page caller contract: the six duties, recovery recipe, and error matrix. |
| [Design](docs/DESIGN.md) | Full design note: alternatives rejected, sizing math, assurance table, and milestones. |
| [Survey](docs/SURVEY.md) | Architectural fit notes across twelve log-backed systems—including where `xf` is a poor fit. |
| [Faults](docs/FAULTS.md) | What the store promises about files, and how we test that. |
| [C API](docs/C_API.md) | Handles, status codes, host callbacks, and zero-copy lending rules. |
| [Tenants](docs/TENANTS.md) | How tenants and large values could come later. |
| [Bounded memory](docs/STATIC_MEMORY.md) | A proposal: node-scoped hard memory budgets, uniform slabs, and loud failure instead of OOMs. |
| [Style](docs/STYLE.md) | How we design, write, verify and review. |
| [Toolchain](docs/TOOLCHAIN.md) | The tools, and how each rule of the style is written in Blood. |
| [`site/`](site) | GitHub Pages site and interactive demos (compaction pacing explorer and `fsync` crash stepper). |

To work on it, read [AGENTS.md](AGENTS.md) first, whether or not you are one.

[Apache 2.0](LICENSE) · [Credits & Prior Art](CREDITS.md)
