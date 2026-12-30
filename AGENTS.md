# `xf`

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

1. [GOALS.md](docs/GOALS.md): current scorecard, subsystem targets, and milestone order.
2. [DESIGN.md](docs/DESIGN.md): what we are building, why, and the milestones.
3. [STYLE.md](docs/STYLE.md): how we design, write, verify and review. It applies to every change.
4. [TOOLCHAIN.md](docs/TOOLCHAIN.md): the tools we use, and how each rule is written in Blood.
5. [FAULTS.md](docs/FAULTS.md): what the store promises about files. Read it before touching
   storage.

Then load the language guide with `blood guide`. Blood is new and changes quickly, so check syntax
with `blood guide` and `blood map --sig` instead of relying on memory.

## Commands

```sh
gate/run.sh          # everything that must pass: run it before you push
gate/run.sh fast     # quick checks and fast tests, for the inner loop
gate/run.sh quick    # rules for the source, types and lints, in seconds
proof/run.sh         # the proof that compaction keeps up; the gate runs it if need be
blood test .         # tests and models only
```

In `rust/`, `cargo test --release` tests the [crate for Rust programs](rust/README.md).

- [`trial/`](trial/README.md) has the runs on real disks, the simulator and the fuzzer. Before a
  release, `trial/soak/small.sh` must pass on the commit that gets the tag. It takes 19 minutes.
- [`compare/`](compare/README.md) measures `xf` beside RocksDB, and
  [FINDINGS.md](compare/FINDINGS.md) says what we learned.
- On a machine that others measure on too, run every benchmark, and any large build, through
  `trial/bench-lock`, so that one runs at a time. The file says how.

## Where things go

The [README](README.md#find-your-way) has a map. Keep the root of the repository to what it lists.

- A test of one file goes beside it, in `NAME_tests.blood`. A model, or a test of more than one
  file, goes in `tests/` of its package.
- A design note goes in `docs/`, and gets a line in the README.
- What a run printed does not go on `main`. That of `compare/` goes to the branch `bench-results`, and
  a line for each run to `compare/summary.tsv`.

## Rules for agents

- Commit as `Pavel Tcholakov <pavel@tcholakov.net>`, with no bot trailer.
- Push to `main` with `gate/run.sh push`. There are no pull requests for now.
- Tune performance only in the order of [DESIGN.md](docs/DESIGN.md#speed), and measure each change
  on the recorded workload in `compare/`.
- Commit subjects are imperative, capitalised and under 72 characters. The body says why.
- Do not go around the gate with `--no-verify`. If a rule is wrong for one place, add that place to
  `gate/exceptions.tsv` with a reason. If it is wrong everywhere, change the gate.
- If a commit removes or changes an assertion or a test, lowers a number in a test, raises a cap in
  `gate/surface.tsv`, or adds an exception, say why on a line of its message that starts with
  `Checks: `. Lower `gate/surface.tsv` caps when you delete or simplify, treat `gate/survivors.tsv`
  as a deletion backlog, and record the four-number scorecard (throughput, tail latency, peak RSS,
  net LOC/state) for every performance change.
- When you fix a bug, add the shortest test that fails without the fix, with its seed if it has one,
  to `regressions_tests.blood` of its package. Once the fix is on `main`, where a push may give it a
  new name, add a line to `gate/bugs.tsv` in a commit of its own.
- **Ratchet up the ratchets.** When a review, bug or mutant finds a class of defect, add a
  mechanical gate rule or a `@budget` test in the same change so the class cannot come back. This
  covers rotted planted patches, test-only dead code, internal-only `pub` items, O(N) work under a
  lock, and trappable code inside a shared lock. A new gate rule gets a failing example in
  `gate/gate_tests.blood`.
- **Garden on triggers, not only the calendar.** Run a holistic cross-cutting review and pruning
  pass before every milestone transition, whenever a core file stays within 2% of its
  `gate/surface.tsv` line cap (the gate warns), or after more than four engine commits since the
  last holistic review or `compare/` run.
- **Answer the replica and recovery questions for a new refusal.** Every new refusal or error mode
  must say what happens on 24 equally sized replicas and what exact caller action clears it. Record
  both with the error in the design note.
- What people read (`README.md`, `docs/*.md`, `*/README.md`, rustdoc and any paper) follows
  [Prose clarity](docs/STYLE.md#prose-clarity). Before you land a new or heavily changed document,
  do a pass for clarity alone, and say so in the commit message.
- A new `.blood` file gets a line in the README of its package. In `engine/`, `disk/` and `embed/` it
  also gets a layer in `gate/layers.tsv`. `gate/run.sh map` prints what uses what.
- Report a check as passing only if you ran it.
- Record design decisions in the repository, not only in a conversation.
