# Transfusion (`xf`)

A small, deterministic key-value storage engine in Blood. It runs under an external log and has no
write-ahead log of its own.

## Read first

1. [DESIGN.md](DESIGN.md): what we are building, why, and the milestones.
2. [STYLE.md](STYLE.md): how we design, write, verify and review. It applies to every change.
3. [TOOLCHAIN.md](TOOLCHAIN.md): the tools we use, and how each rule is written in Blood.
4. [FAULTS.md](FAULTS.md): what the store promises about files. Read it before touching storage.
5. [M2.md](M2.md): the milestone in progress, and what to do first.

Then load the language guide with `blood guide`. Blood is new and changes quickly, so check syntax
with `blood guide` and `blood map --sig` instead of relying on memory.

## Commands

```sh
blood check     # types, effects and ownership
blood lint
blood test .    # tests and models
```

## Rules for agents

- Commit as `Pavel Tcholakov <pavel@tcholakov.net>`, with no bot trailer.
- Push to `main`. There are no pull requests for now.
- Do not tune performance until there is a real workload to measure.
- Commit subjects are imperative, capitalised and under 72 characters. The body says why.
- Report a check as passing only if you ran it.
- Record design decisions in the repository, not only in a conversation.
