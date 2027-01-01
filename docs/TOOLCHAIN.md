# Toolchain

Which language and tools carry out [STYLE.md](STYLE.md) today, and how its rules are written in
them. Replacing a tool changes this file, not the style. A replacement must reach the same
technique, or a stronger one, for every claim it covers.

## Blessed tools

| tool | use it for | status |
|---|---|---|
| Blood 0.0.30 | the whole system | chosen |
| `pkg/verify` | protocol models, conformance with the code, property tests | default; start here |
| Quint | a specification that must stand on its own, or that needs TLA+ tools such as TLC | when needed |
| Lean 4.35 | deductive proof of an algorithm or a model: `proof/run.sh`, which gets it from Nix | when needed |

Blood is pre-alpha and part of the trusted computing base. `workspace.blood` pins its version. An
upgrade gets its own change, with every quality gate passing.

**0.0.23 made release builds slower.** They no longer copy some small functions of `std` into their
callers, and our LZ4 code calls several for each sequence. For the same source as with 0.0.22, one
thread needs 1.9% more instructions a record, and takes 3.5% longer when the store fits in memory.
With `--lto thin`, `blood build` copies them again: the same run was then 1.7% faster than with
0.0.22. We do not use that yet. `blood test` has no such option, so neither the simulator nor the
fuzzers can check that code, and without `ld.lld` the option does nothing and does not say so.

**0.0.28 makes scans slower for some Blood callers.** `trial cost`, medians of 5 runs in turns on a
busy machine, in nanoseconds a call:

| call | 0.0.23 | 0.0.28 | 0.0.28, `--lto thin` |
|---|---|---|---|
| `apply` | 1,672 | 1,478 | 1,422 |
| `table` | 654 | 642 | 625 |
| `memtable` | 391 | 380 | 402 |
| `merge` | 2,388 | 2,433 | 2,546 |
| `scan`, 20,000 pairs | 635,000 | 828,000 | 659,000 |

- **A scan takes 30% longer when another Blood package calls it,** as `trial` does. The loop of
  `Scan.visit` is then compiled in that package, and 0.0.28 no longer copies `BlockPosition.key`,
  `BlockPosition.kind`, `BlockPosition.is_end` and `Block.body` into it, although they are
  `@inline(always)`. Scans from Rust, which go through `xf.embed`, did not get slower.
- **BLAKE3 is still slow for short inputs,** and slower than before at two of the sizes we tried: 1.0
  GB/s for 4 KiB, from 1.9, and 1.3 for 15 KiB, from 1.5. Below 4 KiB it does about 0.6, as before.

**0.0.30 recovers part of that scan cost.** `trial cost`, medians of 5 interleaved runs on devbox,
in nanoseconds a call: `apply` 1,339 → 1,312 (−2.0%), `table` 735 → 735 (+0.1%), `memtable` 486 →
474 (−2.5%), `merge` 2,383 → 2,387 (+0.2%), `scan` (20,000 pairs) 1,049,369 → 886,041 (−15.6%).

We have not repeated the runs of `compare/` with 0.0.28 or 0.0.30.

### Choosing a verification tool

1. **Start with `pkg/verify`.** The model is written in the implementation's language, and `conform`
   and `refine` check it against the real code.
2. **Move a model to Quint** when people who do not read Blood must review it, when it needs a
   second, independent checker, or when its state space is too large to enumerate.
3. **Use Lean** when a claim must hold for all inputs and bounded checking cannot establish it.

Each claim has one authoritative specification. When a model moves, the old one is deleted or
becomes a named cross-check, so that two versions cannot drift apart.

**Quint and Lean verify a model, not the Blood code.** A result from either counts for the
implementation only with a conformance check beside it: replayed traces, or outputs compared with
the model's on generated inputs. The assurance table names both.

### Techniques

In the order of [STYLE.md "Techniques, strongest first"](STYLE.md#techniques-strongest-first).

| technique | tool |
|---|---|
| Impossible by construction | Blood's types, `linear`, `needs`, `caps: []`, `const` assertions |
| Deductive proof | Lean, for models and algorithms: `proof/budget.lean`. Nothing proves Blood code directly. |
| Exhaustive checking | `pkg/verify`: `explore` and `liveness`; Quint |
| Conformance between model and code | `pkg/verify`: `refine`, through `disk/tests/replay_tests.blood`, which runs the code again for each step of a model; `linearizable` for calls on several threads. Where one call takes several steps of a model, follow every state it could be in: `disk/tests/lifecycle_conformance_tests.blood` |
| Property-based testing and fuzzing | `pkg/verify`: `property` and `compare`; `blood test --fuzz`, which is guided by coverage: `trial/fuzz.sh` |
| Simulation | `disk/tests/simulation_tests.blood`: threads that take turns in an order that a seed decides, on a disk with faults; `trial/simulate.sh` for many seeds. `disk/tests/every_order_tests.blood`: every order of two threads around one publish, up to a bound. Both need every wait to go through a service: `DiskLock` for the lock of a store |
| Example tests | `blood test`; golden stores for disk formats, see [below](#golden-stores) |

## The rules in Blood

| rule | in Blood |
|---|---|
| No clock, randomness or I/O | The function has no `needs`, and a test calls it without `provide`. For the engine: it needs `TableFiles` and nothing else, and its tests provide only that. `caps: []` only stops the package from providing I/O itself; a function may still ask for it. |
| Swappable time, disk and network | Services in `needs`. Only `main` and tests use `provide`, except that `xf.disk` provides `TableFiles` to the engine. |
| Typed failures | `fails`. |
| Release cannot be forgotten; results cannot be ignored | `linear`, paired with `defer` or `errdefer`. |
| Checked narrowing | `to_*` silently drops high bits when narrowing, so assert the bound first. |
| Explicit wrapping | `wrapping_*` or `@overflow(wrap)`. Plain arithmetic traps, in release builds too. |
| Pre- and postconditions | `requires` and `ensures` on free functions, checked at runtime. They count as assertions. |
| Integers with limits | `type Progress = u64 where self <= PROGRESS_FULL`. A value that the compiler cannot prove to be one is refused, unless `Progress(x)` checks it at runtime. Two such types with the same limits are still interchangeable, so different quantities need structs. |
| Compile-time checks | A `const` whose initializer asserts. `blood check` does not evaluate it. `blood test` and `blood build` do, if what they reach uses it, so put the assertion into a constant that is in use. |
| No allocation, no copies, few steps | A private test wrapper with `@budget(max_heap_allocs: 0, max_buffer_copies: 0, max_steps: ..)`, in `engine/tests/allocation_tests.blood`. Each wrapper sets budgets for its own scenario and path, and traps when it exceeds them. |
| Bounded loops and work per cycle | `for` over a bounded range, or `while` whose iterations are bounded by `input.len()` or a named cap, even if it ends early. The gate refuses `loop {` and `while true` in `engine/`, `disk/` and `embed/`. |
| Struct size and constant pins | `std.mem.size_of<T>()` in `engine/tests/layout_tests.blood` pins the exact sizes of the pooled, high-count and hot-path structs, and the tests pin the slab, node and cache-table relationships that depend on them. |
| No defaults | No struct field defaults and no `default()` for such options. |
| Fallback values | `??`. |
| Unreachable code | `assert false`, which never returns since Blood 0.0.22: `let .Some(x) = y else { assert false }`. No exit after it, because nothing could test that. In tests, let the failure out with `?`. |
| Narrow visibility | Items are public unless marked, so write `pub` or `priv` on every one. |
| Hidden copies | `m.get(k)` clones on a hit; `m.get_view(k)` borrows. |
| Unsafe and foreign code | `std.Unsafe` and `extern service`, in packages that declare `ffi`. |
| Failure crossing into another language | A trap in a Blood library returns zero. Check `blood_last_trap_code()` after every call. |
| Naming | `blood guide naming`. `as_*` views, `to_*` copies, `into_*` consumes. |
| Interface comments | `///`. |

## Enforcement

| enforced by | rules |
|---|---|
| Compiler | effects, `linear`, typed failures, overflow checks, assertions in release builds |
| Tests | allocation budgets; undefined behaviour with `--asan`, `--tsan` and `--ubsan` |
| [`gate/run.sh`](../gate/run.sh), before each commit and push, and on GitHub once a week | the rules below, the proof, `blood check`, `blood lint` without a single finding of ours, and all tests |
| Review only | everything else in STYLE.md |

The full gate runs the heavy Blood test files that do not use `@budget` in parallel `--release`
shards; this keeps every assertion and overflow check while cutting their run time. Files with
`@budget` tests stay in `--dev` shards, because `-O3` makes their instrumentation much slower, and
the remaining test files are split across the other `--dev` shards. `gate/run.sh fast` runs `quick`,
`allocs`, those `--dev` shards and the fast Rust targets for the inner loop. It does not replace
`gate/run.sh` or `pre-push`, which still run every Blood and Rust test.

The gate's own rules, each with a test that breaks it in `gate/gate_tests.blood`:

| rule | in Blood | in Rust |
|---|---|---|
| 100 columns; no tabs, no spaces at the end of a line | the gate | the gate |
| Indentation | by multiples of 4 | `cargo fmt` |
| 70 lines that run in a function | the gate; a test is one too | Clippy |
| `///` on what is public | the gate, except in tests | `missing_docs` |
| `pub` or `priv` on every item and field | the gate | |
| `// Fits: ` or an assertion above a narrowing `to_*` | the gate | Clippy |
| No recursion, however long the cycle | the call graph of `blood show --callers`. It does not see calls through a service. | |
| A file uses only files of lower layers, by [`gate/layers.tsv`](../gate/layers.tsv) | the gate, for `engine`, `disk` and `embed`, from `blood show --callers`. It does not see calls through a service. | |
| The README of a package names each of its files, except tests | the gate | |
| One condition in each assertion | the gate | |
| Whoever changes a store's files has a `DiskPermit`, which only `Directory.open`, `take_turn` and `try_turn` make | the compiler, for whoever calls a function of `disk/directory.blood` or `disk/turn.blood`. The gate, for making a permit in another file of `xf.disk`. Neither sees a direct call of `std.sys.Fs`; the simulator does. | |
| No `loop {` or `while true` in non-test `engine/`, `disk/` and `embed/` files | the gate | |
| No dead non-test functions in `engine/` or `disk/`, except `@export` items and API in `gate/api.tsv` | the gate (`dead-code`), from `blood map --all --json` and `blood show --callers --json` | |
| No internal-only `pub fn` in `engine/` | the gate (`internal-pub`), from the same reports; free functions must be used outside `engine/`, while a method is flagged only when all its callers are in its own file because Blood keeps `priv` methods to one file | |
| No allocating function or `Block.between`, `Block.find`, `Block.check`, `Block.enter` or `decompress` reachable from a checked shared `Env` mutex closure | the gate (`env-lock-calls`), from the call graph and the mutex closures in `engine/env.blood`, `engine/cache_shards.blood` and `engine/oversize.blood`; it follows helpers transitively and reports a `caller -> callee` pair | |
| Every file of `engine/` and `disk/` in `gate/layers.tsv` is on the list of files to plant bugs in | the gate (`mutants-coverage`), from `MUTATED` in `gate/mutants.blood` | |
| Copies of `Config.default` agree with it | the gate (`presets`), for `CONFIG` in `compare/src/xf.rs` and the limits in `site/pacing.html` | |
| `// SAFETY: ` on unsafe code; no `unwrap` outside tests | | Clippy, in `rust` |
| Commit messages, and who commits | the gate | the gate |
| A check that is removed, changed or lowered is explained | the gate | the gate |

An `expect` in Rust is an assertion if its message names what must hold, so it stays allowed.

**Assertions** may not become rarer. Each package needs a floor in
[`gate/density.tsv`](../gate/density.tsv) for assertions per function that is not trivial. The gate
counts assertion lines and fails a package below its floor. Review checks that each assertion states
an independent invariant. The floors cover `gate` and `trial` too.

**Layouts and constants** are pinned in `engine/tests/layout_tests.blood`. `std.mem.size_of<T>()` is
a compiler-provided constant, so a change in padding or field size breaks that test before it
changes a memory budget. Add a pin when a new pooled or high-count type lands.

**Allocating functions** in `engine/` may not grow unseen. `gate/run.sh allocs` runs
`blood profile --alloc` and fails on any `engine/` function with an allocator relocation that is not
listed in [`gate/allocating.tsv`](../gate/allocating.tsv). Remove lines as
[STATIC_MEMORY.md](STATIC_MEMORY.md) shrinks the list.

**Public surface and file size** may not grow silently. `gate/run.sh quick` fails if a core package
exceeds its public-item or max-file-line cap in [`gate/surface.tsv`](../gate/surface.tsv). It also
prints a non-fatal warning for each core non-test file within 2% of its line cap, so pruning starts
before the next change is blocked. Lower the caps when you simplify or delete; raising a cap
requires a `Checks: ` line in the commit message. The same goes for the limits of the [small
soak](../trial/soak/README.md#the-small-soak) in
[`trial/soak/limits.tsv`](../trial/soak/limits.tsv).

**Dead code and internal-only public items** may not grow silently. `gate/run.sh quick` fails when
a non-test function in `engine/` or `disk/` has no non-test caller, unless it is `@export` or listed
with a reason in [`gate/api.tsv`](../gate/api.tsv). That list holds only external Blood library API
that nothing in this workspace calls outside tests. The gate rejects an entry that is malformed,
names no function in the map, is not `pub`, or already has a non-test caller. It also fails when a
free `pub fn` in `engine/` is used only inside `engine/`, or a `pub` method only inside its own
file; a method used by another file of the package stays `pub` because Blood keeps a `priv` method
to its file. Test-only private helpers needed while tests move belong in
[`gate/exceptions.tsv`](../gate/exceptions.tsv), not in the API list.

**The list of files for planted bugs** is complete. `MUTATED` in
[`gate/mutants.blood`](../gate/mutants.blood) lists every file of `engine/` and `disk/` that
[`gate/layers.tsv`](../gate/layers.tsv) has. `gate/run.sh quick` fails (`mutants-coverage`) if one is
missing, so `gate/mutate.sh` cannot skip a new file unseen. The rule checks only the list, not that
a file gets a bug: one with nothing to change, such as `disk/read_ahead.blood`, may get none. To
leave a file out, add it to [`gate/exceptions.tsv`](../gate/exceptions.tsv) with a reason.

**Copies of the default configuration** cannot fall behind. `gate/run.sh quick` reads the numbers of
`Config.default` in `engine/config.blood`. It fails (`presets`) if a field of `CONFIG` in
`compare/src/xf.rs` differs, if `MIB` there is not `1 << 20`, or if `MEMTABLE_LIMIT` or
`LEVEL_LIMITS` in `site/pacing.html` differs. It also fails if one of those two limits is not a whole
number of MiB, as the page could not show it. It ignores comments and does not read prose, so change
the text around those numbers by hand.

**Shared `Env` locks** hold only non-trapping bookkeeping. `gate/run.sh quick` checks the blocks
under the `EnvBook` lock (`with_book` and its wrappers), cache shard locks, and the `OversizeGate`
book. It ignores `resize_lock` and the non-mutex `Shared` borrows such as `e.shared.with`. From
every direct callee in a checked block it follows the call graph transitively and fails
(`env-lock-calls`) when it reaches a function in [`gate/allocating.tsv`](../gate/allocating.tsv) or
`Block.between`, `Block.find`, `Block.check`, `Block.enter` or `decompress`. A finding names the pair
`caller -> callee`, so an exception covers only that call in that caller. Keep block searching,
parsing and allocation outside those locks.

**Large table sets** stay O(1) to report from a `ReadState`.
[`engine/tests/scale_budget_tests.blood`](../engine/tests/scale_budget_tests.blood) holds 10,000
synthetic tables, reports their metadata under a tight `@budget(max_steps: ...)`, and runs the
production `read_handle_drop_unused` path under a budget while checking that `Env` receives the
exact metadata sum. Restoring a walk over all tables or reporting zero traps the budget or fails
the assertion.

**The proof** in `proof/` is checked when `engine/plan.blood`, `engine/config.blood` or the proof
itself changes.

**The ledger** in [`compare/`](../compare/README.md) falls behind when the engine changes. The gate
says so and lists the commits, but does not fail, because measuring needs a machine that others use
too.

**Exceptions** go in [`gate/exceptions.tsv`](../gate/exceptions.tsv), each with a reason. One that
is no longer needed fails the gate.

**A commit that touches a check says why.** The gate looks for assertions and tests that are gone or
changed, for lower numbers in tests, and for new exceptions. It wants a line in the message that
starts with `Checks: `. Deleting a package floor from `gate/density.tsv` or adding a line to
`gate/allocating.tsv` or `gate/api.tsv` requires that line too. The gate compares lines, so a new
name in an assertion counts as a change.

**Bugs that were found** are listed in [`gate/bugs.tsv`](../gate/bugs.tsv): the commit that fixed
each one, what found it, its cause, and the test that would catch it again. The gate fails if that
test is gone, if the commit is not in the history, or if a line is there twice. Bugs without a short
test of their own get one in `regressions_tests.blood` of their package.

**Layers** keep files from needing each other in a circle, so that each can be read with only those
below it in mind. `gate/run.sh map` prints what each file of the store uses and offers. If a file
needs one that is not below it, move what they share down before you change a number.

**The store as a dependency** has to work too, for a Blood project that gets it by Git. The gate
builds the code of the [Blood tutorial](BLOOD_TUTORIAL.md) as such a project, from the last commit.

**Links** from one of our documents to a file or a heading must lead there. The gate does not follow
links to other sites, and does not read what `compare` printed.

### Ratchet up the ratchets

When a review, bug or mutant finds a class of defect, the fix includes a mechanical rule or a
budgeted test that catches that class: a rotted planted patch, test-only dead code, an
internal-only `pub` item, O(N) work under a lock, or trappable code inside a shared lock. Each new
gate rule gets a failing and a passing example in `gate/gate_tests.blood`; each new budget sets its
limit about one and a half times what the code costs now, so it notices a changed algorithm rather
than a small change.

Run a holistic cross-cutting review and pruning pass before every milestone transition, whenever a
core file stays within 2% of its `gate/surface.tsv` line cap, or after more than four engine commits
since the last holistic review or `compare/` run. The near-cap warning and the ledger warning say
when a trigger is close.

Every new refusal or error mode says what happens on 24 equally sized replicas and what exact caller
action clears it.

### Mutation testing

`gate/mutate.sh` plants small bugs in the modules that hold data, one at a time, and runs all tests
on each. It turns `<` into `<=`, `==` into `!=` and `&&` into `||`, drops `+ 1`, `- 1` and `!`, and
deletes calls. The runner does not delete assertions: removing a check alone introduces no fault
in the code it checks. A bug that no test notices needs a test or a line in
[`gate/survivors.tsv`](../gate/survivors.tsv) that says why it cannot matter.

All of them take about three hours, so it is not part of the gate. Run it after a change to one of
those modules, with the module's name to try only its bugs. That takes about ten minutes.

### Enforced now, or deferred

Every rule in STYLE.md applies now, except these and the places that `gate/exceptions.tsv` names.
Breaking any other rule needs a fix, not an entry here.

| deferred rule | today | applies from |
|---|---|---|
| Core packages do not allocate; allocate at startup, never on the hot path | the engine allocates for each operation | each hot path, when it is optimized |
| Tests check for allocation on hot paths | `engine/tests/allocation_tests.blood` covers the paths that were optimized: writing, walking, searching and compressing blocks, asking filters, copying entries, and applying a record that finds nothing to compact | the same: the change that optimizes a path adds its budget |
| Every pooled or high-count struct has a pinned size | `engine/tests/layout_tests.blood` pins the current types; a new one is caught in review, not by a gate rule | now for the listed types; an automatic check for new types is deferred |
| Critical qualities meet their target technique | the assurance table in DESIGN.md records each gap | before production; [most gaps are being closed now](DESIGN.md#stronger-checks) |

## Golden stores

`disk/golden/` holds a small store and an export of it for each format version. Tests in
`disk/tests/golden_tests.blood` open them, compare the root and all reads with a pinned text, and
write the same log again to compare every byte. If one fails, stored bytes have changed.

- If that was an accident, fix the code. Do not change the kept files.
- If it was meant, change `MANIFEST_MAGIC` or `TABLE_MAGIC`. Then write the new directory, which is
  named after both, with `XF_GOLDEN=write blood test disk/tests/golden_tests.blood -k 'new
  directory'`, and commit it. The directories of older formats stay: they check that those stores
  are refused and left alone.

## Periodic upkeep (planned after 0.0.1)

Like compaction in `xf`, codebase upkeep should run in small, scheduled slices instead of rare
all-hands cleanups. After 0.0.1, `gate/` will add a rotating upkeep ratchet backed by
`gate/upkeep.tsv`:

- **Trigger:** every 8 commits or 1,000 changed lines since the last upkeep commit opens one slot.
- **Rotation:** six fixed slots cycle in order — (1) redundant or slow tests, (2) `gate/layers.tsv`
  and `gate/run.sh map` dependency hygiene, (3) comments and prose clarity, (4) `gate/exceptions.tsv`
  and `gate/survivors.tsv` audit, (5) `docs/` and README drift against code, and (6) dead code and
  over-complex helpers.
- **Backpressure:** like `RootWaiting`, at most one upkeep slot may stay open. A warning fires when
  a slot opens; the gate blocks further feature commits if a second slot opens before the first
  closes.
- **Verification:** each upkeep commit names its slot and either removes debt or records why nothing
  needed work. Judgment slots (tests, prose, modularity) require a second-model review pass.
