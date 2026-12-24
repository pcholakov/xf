# Transfusion (`xf`)

An embedded, ordered key-value store for programs that already have a log. It is written in
[Blood](https://github.com/anomalyco/blood), and has a crate for Rust.

- **Your log is the only one.** `xf` has no write-ahead log. After a crash, the program replays the
  records since the last root that was durable.
- **Replicas hold the same bytes.** Stores that apply the same records build identical tables, so
  comparing one hash shows whether they agree.
- **Compaction keeps up.** It runs in small slices on a schedule that the log sets, within a budget
  that is [proved](proof/budget.lean) to suffice.
- **Checkpoints and exports are small steps.** A root is a short manifest that names immutable
  tables by the hash of their content.

This is an experiment. The interface and the files change without notice.

## Try it

It takes Blood 0.0.22, Rust and `clang` 16 or newer, on Linux on x86-64.

```sh
cd rust && cargo run --release --example words    # a store in a Rust program
blood test .                                      # the tests and models of the store
```

## Find your way

| the store | |
|---|---|
| [`engine/`](engine) | The state machine: takes log records, compacts, and defines roots. No clock and no I/O of its own. Its [README](engine/README.md) says what is in which file. |
| [`disk/`](disk) | Keeps the engine on a disk: files, locking, publishing, recovery and exports. |
| [`embed/`](embed) | The C interface that other languages call. |
| [`rust/`](rust) | The crate for Rust programs. |

| how we check it | |
|---|---|
| [`engine/tests/`](engine/tests), [`disk/tests/`](disk/tests) | Models, simulation, fuzzing and faulty disks. The tests of a single file are beside it. |
| [`proof/`](proof) | The proof, in Lean, that compaction keeps up. |
| [`trial/`](trial) | Runs on real disks: crashes, failing syncs, exports, and a soak of several days. |
| [`compare/`](compare) | The work of a Restate partition on `xf` and RocksDB, and [what we learned](compare/FINDINGS.md). |
| [`gate/`](gate) | The rules for the source and for commits. It runs before each commit and push. |

| what to read | |
|---|---|
| [Design](docs/DESIGN.md) | What we are building and why, how it works, and the milestones. **Start here.** |
| [Faults](docs/FAULTS.md) | What the store promises about files, and how we test that. |
| [Tenants](docs/TENANTS.md) | How tenants and large values could come later. |
| [Style](docs/STYLE.md) | How we design, write, verify and review. |
| [Toolchain](docs/TOOLCHAIN.md) | The tools, and how each rule of the style is written in Blood. |

To work on it, read [AGENTS.md](AGENTS.md) first, whether or not you are one.

[Apache 2.0](LICENSE)
