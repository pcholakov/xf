# Transfusion (`xf`)

A small, deterministic key-value storage engine in Blood. It runs under an external log and has no
write-ahead log of its own.

## In a new clone, before anything else

```sh
gate/run.sh install
```

Git then runs the gate before each commit and push. A clone without this can push anything, and one
did. GitHub runs the gate on `main` only once a week, after the fact. Prefer a worktree of a
clone that has it.

## Read first

1. [DESIGN.md](DESIGN.md): what we are building, why, and the milestones.
2. [STYLE.md](STYLE.md): how we design, write, verify and review. It applies to every change.
3. [TOOLCHAIN.md](TOOLCHAIN.md): the tools we use, and how each rule is written in Blood.
4. [FAULTS.md](FAULTS.md): what the store promises about files. Read it before touching storage.

Then load the language guide with `blood guide`. Blood is new and changes quickly, so check syntax
with `blood guide` and `blood map --sig` instead of relying on memory.

## Commands

```sh
gate/run.sh          # everything that must pass: run it before you push
gate/run.sh quick    # rules for the source, types and lints, in seconds
proof/run.sh         # the proof that compaction keeps up; the gate runs it after a change to a limit
blood test .         # tests and models only
```

`trial/` runs the store on a real file system. `trial/crash.sh` says how to crash it on LazyFS, and
this measures it:

```sh
blood build xf.trial.main -o /tmp/xf-trial/trial
/tmp/xf-trial/trial workload MIB | /tmp/xf-trial/trial measure DIR    # DIR must not exist
```

`DIR` belongs on the disk to measure. `trial/run.sh` does the same with a limit on memory, and says
how the disk was used. `trial/disk.sh` measures the disk alone. `trial/export.sh` exports the store
while it runs, and compares what a new process makes from one of the exports.

`rust/` is the [crate for Rust programs](rust/README.md). In that directory:

```sh
cargo test --release
```

`compare/` runs what a Restate partition does against `xf` and RocksDB. Its
[README](compare/README.md) says how, and [FINDINGS.md](FINDINGS.md) what we learned.

`trial/soak/` runs two replicas for days, kills them, and checks every read. Its
[README](trial/soak/README.md) says how.

On a machine that others measure on too, run every benchmark, and any large build, through
`trial/bench-lock`, so that one runs at a time. The file says how.

`trial/cost.sh` compares what calls cost from Blood and from Rust.

`trial/fuzz.sh` fuzzes everything that decodes bytes, guided by coverage. `trial/boundary.sh` calls
the C interface with anything, with a sanitizer in the store. `trial/simulate.sh` runs two stores,
their readers and their exports on a faulty disk, in orders that seeds decide. Each runs for as long
as you say. As root, `trial/replay.sh` checks what a store's disk held after every flush, on ext4,
XFS or Btrfs, and `trial/flakey.sh` makes the syncs of those fail.

## Rules for agents

- Commit as `Pavel Tcholakov <pavel@tcholakov.net>`, with no bot trailer.
- Push to `main` with `gate/run.sh push`. There are no pull requests for now.
- Tune performance only in the order of [DESIGN.md](DESIGN.md#speed), and measure each change on the
  recorded workload in `compare/`.
- Commit subjects are imperative, capitalised and under 72 characters. The body says why.
- Do not go around the gate with `--no-verify`. If a rule is wrong for one place, add that place to
  `gate/exceptions.tsv` with a reason. If it is wrong everywhere, change the gate.
- If a commit removes or changes an assertion or a test, lowers a number in a test, or adds an
  exception, say why on a line of its message that starts with `Checks: `.
- When you fix a bug, add the shortest test that fails without the fix, with its seed if it has one, to
  `regressions_tests.blood` of its package. Then add a line to `gate/bugs.tsv`.
- Report a check as passing only if you ran it.
- Record design decisions in the repository, not only in a conversation.
