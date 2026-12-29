# Style

This is how we design, write, verify and review code in every component of the system. It is
self-contained: each rule comes with its reason, and nothing else needs to be read to apply it.
It names no language or tool. [TOOLCHAIN.md](TOOLCHAIN.md) records the ones we use today, and how
each rule is written in them. Tools change; these rules do not.

## Terms

| term | meaning |
|---|---|
| component | A part of the system with its own design note, such as the log, the storage engine or a sequencer. Usually one package or a few. |
| design note | The component's `DESIGN.md`, at its root. It records the decisions and the alternatives rejected, the performance sketch, the assurance table and the trusted computing base. |
| module | Any unit that hides a design decision behind an interface: a type with its operations, a file or a package. |
| layer | An abstraction boundary between a caller and the code it calls. |
| core package | A package holding a component's critical algorithms and data structures. It performs no I/O and, once it ships, does not allocate on the hot path. |
| hot path | The code executed for every request in the common case. |
| protocol | An interaction among processes that must preserve a guarantee across faults. |
| invariant | A property that holds whenever control is outside the code that maintains it. |

## Priorities

1. **Safety, then performance, then developer experience.** When they conflict, that order
   decides. All three are won in design, not recovered afterwards.
2. **Complexity is the cost we manage.** Complexity is anything that makes a system hard to
   understand or change. It shows up as:
   - change amplification: a simple change touches many places;
   - cognitive load: a developer must hold a lot in mind to make a change safely;
   - unknown unknowns: it is not obvious what must change, or what a change will break.

   It comes from dependencies (code that cannot be understood on its own) and obscurity
   (important information that is not obvious). It accumulates in small increments, so no
   increment is too small to matter.
3. **Work strategically.** Working code is not enough.
   - Every change leaves the design at least as clean as it found it.
   - Across a team's work in a release, roughly a tenth to a fifth of the effort goes into
     improving the design rather than adding behaviour. Individual changes need not meet that
     ratio.
   - Fix a design problem when it appears; postponed fixes compound.
4. **Decide what matters, and make it obvious.** Spend design effort where it pays: the hot path,
   trust boundaries, and interfaces that others depend on. Keep everything else simple.

## Assurance

**Every critical quality is established with the strongest technique available. We change tools
or implementation to reach that technique; we never weaken the claim to fit a tool.** This is
"define errors out of existence" applied to verification: the best bug is one that cannot be
expressed, and the next best is one a proof rules out.

A quality is critical if its failure would:

- lose or corrupt data;
- violate a documented guarantee, such as consistency, durability or isolation;
- break a compatibility contract; or
- stop the system making progress while it still looks healthy.

The design note's assurance table has one row per critical quality, with these columns:

- the claim, stated precisely;
- the technique used now;
- the technique required before production;
- what each technique covers: all inputs, or the stated bounds.

### Techniques, strongest first

1. **Impossible by construction.** Types and newtypes, ownership, code that cannot allocate or
   perform I/O, compile-time assertions, and representations in which the bad state cannot be
   written down.
2. **Deductive proof.** A machine-checked proof that code meets its specification for all inputs,
   or an inductive invariant of a model.
3. **Exhaustive checking.** A checker explores every behaviour within a bound.
   - Over fixed-size inputs, exploring every input is a proof.
   - Otherwise the result holds only within its bounds. State the bounds with the result, and
     never call it a proof.
4. **Conformance between model and code.** Either replay traces generated from a checked model
   against the implementation, or check recorded histories of the implementation against the
   model's guarantees.
5. **Property-based testing and fuzzing.** Generated inputs, checked against stated properties or
   an independent oracle.
6. **Example tests.** Documentation, regression pins and golden vectors.

### Rules

- **Start at the top of the list.** Take the first technique that can express the claim for
  this code, even if that means reshaping the code or changing tools. Record each stronger
  technique passed over, and why it cannot reach the claim.
- **Prototype fast, ship proven.**
  - While a design is still changing, a quality may sit on a weaker technique than its target. The
    assurance table records both.
  - The gap is a recorded obligation. Code does not reach production until every critical
    quality meets its target.
  - The same holds for the rules on allocation. A prototype may allocate freely. TOOLCHAIN.md lists
    which rules are deferred, and until when. A rule that is not on that list applies now.
- **Specify and check protocols before implementing them.** Before writing a protocol's code:
  - write its model, with the header described below;
  - state its fault assumptions and its safety properties;
  - check it, at least by bounded exhaustive checking.

  A model can be changed in hours; a protocol bug found in production costs far more.
- **Prefer what the strongest technique can see.** Choose implementations that the strongest
  available verifier can check. For example, plain safe code that the compiler vectorizes beats
  hand-written intrinsics that no verifier models. When a tool cannot express what we need,
  change the code's shape or replace the tool.
- **A proof is only as good as its specification.** Check every specification from more than one
  side:
  - **A witness for each property.** Show a reachable state in which the property could fail if
    the system were wrong. A property that holds only because no interesting state is reachable
    is vacuous.
  - **An independent oracle.** A separately written reference model, such as an exhaustive search
    or a plain list of everything that happened, cross-checks the specification.
  - **Mutation analysis.** Small deliberate changes to the code, called mutants, should each break
    a test or a proof. Every surviving mutant is classified: a missing test, a specification that
    does not constrain that behaviour, or a change that preserves behaviour.
  - **Prose against formal.** Reviewers check that the prose of a specification says what its
    formal part says.
- **Every assertion is a proof obligation.** Where code is verified, the verifier discharges it.
  Elsewhere it is a runtime check that tests try to violate.
- **A model explains itself.** Its file opens with what it models, the faults it allows, what it
  assumes and the bounds it covers. The file is the one that is checked automatically. The design
  note links to it, and does not restate it, so the two cannot drift apart.
- **What cannot be proved is measured.** Latency, throughput and probabilistic qualities get a
  stated measurement method, sample sizes, and an analytical bound where one can be derived.
- **Ratchet up the ratchets.** Whenever a review, bug or mutant finds a class of defect, add a
  mechanical gate rule or a budgeted test that makes the class hard to reintroduce: a rotted planted
  patch, test-only dead code, an internal-only `pub` item, super-linear work under a shared lock,
  or trappable code inside a shared lock. A rule that allows exceptions keeps a short list with a
  reason for each entry. A rule is not finished until a test shows what it rejects and what it
  accepts.

### Trusted computing base

A proof is only as good as its assumptions.

- The design note's "Trusted computing base" section lists every assumption the component's
  proofs rest on:
  - assumed facts;
  - functions whose bodies are trusted rather than verified;
  - trusted specifications of external code;
  - unsafe operations modelled as no-ops;
  - excluded functions;
  - the compiler and the verification tools themselves.

  Each entry says why it is trusted.
- Unproven assumptions never land on the main branch as shortcuts. Every one must be in that
  list.
- Proofs cover every exported operation and its whole call graph.
- Verified builds and shipping builds compile the same executable code, for the same targets and
  features.
- A proof that passes only sometimes, for example under a resource limit, counts as failing.

## Design

### Deep modules

- **A module is worth what it hides, minus what its interface costs to learn.** Aim for small
  interfaces over substantial implementations.
- **The interface is more than the signatures.** It includes ordering constraints, side effects,
  errors, performance and every assumption a caller must know. All of it counts toward the cost.
- **Example.** A replicated log that offers `append` and `read` is deep if it hides quorum
  tracking, segment files, checksums, caching and recovery. A wrapper that exposes `open`, `seek`,
  `read` and `close` in the same shape as the file system beneath it is shallow: it adds
  interface without hiding anything.
- **Many small types, each adding a little, are a symptom, not a virtue.** Prefer fewer, deeper
  modules.

### Subtract first

Adding code is easy; deleting it is where simplicity comes from. Follow these habits before adding
new abstractions or optimizations:

- **Question every requirement.** Every configuration field, public error variant, and gate
  exception must name the concrete workload, fault, or proof that breaks if it is removed. If
  nothing breaks, delete it.
- **Prefer a fixed capacity to growth machinery.** A bound sized once at startup removes retry
  loops, growth branches, fragmentation and untested failure paths. Delete them rather than
  keeping them as fallbacks.
- **Treat surviving mutants as a deletion backlog.** A surviving mutant in `gate/survivors.tsv` is
  either a missing test or dead defensive code that should be deleted—never an ignore list that
  grows unchecked.
- **Ratchet public surface and file size down.** Core packages stay within their public-item and
  file-length caps in `gate/surface.tsv`. Lower the caps whenever you simplify or delete; raising a
  cap requires an explicit justification.
- **Run scheduled deletion-only reviews.** Roughly every 20 feature commits or per milestone, run a
  review that may only propose deletions, merges, and simplifications—including pruning brittle unit
  tests already subsumed by simulation or mutation tests.
- **Garden on triggers.** Run a holistic cross-cutting review and pruning pass before every
  milestone transition, whenever a core file stays within 2% of its line cap, or after more than
  four engine commits since the last holistic review or recorded benchmark run. Debt should not
  wait for a release date.
- **Score every performance change on four numbers before merging:** throughput (NVMe and EBS), tail
  latency (p99, p99.9, max), peak RSS, and net lines / new state added. Reject speedups whose
  complexity or tail-latency cost outweighs their steady-state gain.

### Information hiding

- **Each design decision lives in exactly one module.** A decision might be a format, a layout,
  an algorithm or a policy.
- **Information leakage** is when two modules both depend on the same decision. Then changing it
  means changing both, and the boundary is wrong. A deliberate change to a public contract is
  different: it is expected to reach callers.
- **Private fields are not information hiding if accessors expose every one of them.**
- **Decompose by knowledge, not by execution order.** Splitting a request path into decode,
  validate and apply modules that all know the message format is temporal decomposition. Group
  code that shares knowledge, even if it runs at different times.
- **Avoid overexposure.** The common case must not have to learn about rare features. Rare
  options get their own entry points.

### General-purpose interfaces

- **Design interfaces for the abstraction, not for today's caller.** "Somewhat general purpose"
  is the target: the interface covers today's needs without mentioning them. Do not build for
  hypothetical callers.
- **Questions to ask of an interface:**
  - What is the simplest interface that covers every current need?
  - In how many situations will it be used?
  - Is it easy to use for today's needs?
- **Keep general-purpose mechanism apart from special-purpose policy.** Special cases belong
  either above the interface, in the caller that has them, or below it, inside the
  implementation. They never belong in the interface itself.

### Layers

- **Each layer provides a different abstraction from the layers next to it.** A method that
  forwards to another method with the same signature adds interface without adding depth: merge
  the layers.
- **Exception: a layer that enforces something.** Forwarding is justified when the layer enforces
  ownership, validation or a platform boundary, or when it dispatches between implementations.
  Use decorators sparingly; each adds interface.
- **Pass-through variables are the same problem.** A value threaded through many signatures only
  to reach one deep function belongs in a context struct that the layers share.

### Pull complexity down

- **A module absorbs hard cases so that its callers don't have to.** For example, a buffer pool
  zeroes recycled pages rather than requiring every caller to.
- **Prefer computing a value to exposing a configuration parameter.** Each parameter pushes a
  decision onto someone who usually knows less than the module does. Example: a retry interval
  derived from measured latency, rather than one the operator must tune.
- **Expose a parameter only when the right value genuinely depends on the deployment.** Then give
  it units, a valid range and a reasoned preset.

### Together or apart

Combine pieces of code when they:

- share information;
- are always used together;
- overlap conceptually; or
- cannot be understood without each other.

Combining also helps when it simplifies the interface or removes duplication.

Separate general-purpose code from special-purpose code.

Within a module, split a function only when each piece is an abstraction of its own. Two
functions that must be read together are worse than one longer function.

### Define errors and special cases out of existence

Every error case and special case is code that must be written, tested and understood. Remove
them by design:

- **Choose semantics in which the error cannot arise.** Deleting a missing key succeeds. Reading
  past the end of a log returns nothing.
- **Choose representations in which special cases vanish:**
  - a sentinel that compares correctly without a check, such as zero meaning "older than
    everything";
  - an epoch stamp that makes stale data read as empty, instead of a clearing pass.
- **Mask errors at a low level.** For example, a transport retries a transient failure itself.
- **Aggregate errors.** Many failure sources map to one handling path, such as a request loop with
  a single abort path.
- **Crash on errors that are rare and unrecoverable,** and on any error that means our own code is
  wrong. Assertions do this.

Whatever remains splits in two. Errors caused by input are returned to the caller. Errors caused
by our own bugs are assertions.

### Design it twice

For any non-trivial interface or data structure, write at least two genuinely different designs
into the design note before writing code, and say why one won. The rejected designs stay
recorded, with the condition under which they would be reconsidered.

### Configuration

- **No defaults for anything that affects correctness or capacity.** Every such option is
  explicit at the call site, so that a reader sees the decision.
- **Named presets keep the common case simple.** For example, a `single_region` preset is chosen by
  name and its values are justified where it is defined.
- **Pass options to library functions explicitly** instead of relying on their defaults, which
  may change.

### Consistency and obviousness

- **Follow the existing convention.** Once a convention exists, follow it. "I have a better idea"
  is not a reason to break it. Either change it everywhere or not at all.
- **Code is obvious when a reader's first guess about it is correct.** Avoid:
  - generic containers, such as tuples or pairs, for data that has names: use a struct;
  - control flow that is hard to follow, such as callbacks or handlers, without documenting when
    they run;
  - code that violates expectations, such as a function named `get` that mutates.
- **Prefer composition to inheritance-like reuse.** Avoid interface hierarchies, and avoid default
  methods whose behaviour implementors must know about.

### Programmer-facing interfaces

An interface other programmers call should be boring and unsurprising. Build a pit of success:
the easiest way to use it is the correct way, and getting it wrong takes deliberate effort. Leave
no loaded footguns lying around.

- **The default is the safe choice.** A plain call does the thing that cannot violate a guarantee.
  For example, writing a key also records it as read, unless the caller asks for a blind write.
- **Danger is opt-in and named.** A variant that weakens a guarantee has a longer name that says
  what it gives up (`write_blind`, not a `bool` argument), so it stands out in review.
- **Make misuse unrepresentable before making it detectable.** Prefer types that cannot be
  combined wrongly, such as newtypes, builders that only expose valid next steps, and values
  consumed on use. When misuse cannot be ruled out by types, fail loudly at the first call that
  goes wrong, not later and somewhere else.
- **No surprising defaults, no hidden modes.** Behaviour never depends on global state, call
  order the caller cannot see, or a setting made elsewhere.
- **Same shape, same meaning.** Similar operations take their arguments in the same order and
  report errors the same way, across every interface in the system.
- **Write the misuse first.** When designing an interface, list how a hurried caller would get it
  wrong, and change the design until each of those mistakes either cannot compile or fails
  immediately with an error that says how to fix it.

### Performance by design

- **Prefer steady performance over peak performance.** Never trade predictable latency and sustained
  throughput for higher burst or peak numbers. High variance is a defect.
- **Sketch first.**
  - Estimate the four resources: network, disk, memory and CPU, each for both bandwidth and
    latency.
  - Optimize the slowest resource first, adjusted for how often it is used.
  - Record the sketch in the design note.
- **Prefer natural efficiency.** Choose designs that are fast without special effort over designs
  that need tuning to become fast.
- **Design around the hot path.**
  - Identify the minimum work the common case must do, and design the data structures around it.
  - Move special cases off the hot path.
- **Batch,** to amortise network, disk, memory and CPU costs.
- **Bound algorithmic cost as explicitly as memory.** Every operation states its worst-case cost
  per record: either a strict per-record cap (`O(1)` or a named bound) or an amortised bound paired
  with the cap that limits any burst. A hidden scan or retry whose length depends on the data is a
  complexity defect, not an optimisation detail.
- **Keep the control plane apart from the data plane.** Batching makes room for safety checks in
  the control plane without slowing the data plane.
- **Give the CPU large, predictable chunks of work,** without data-dependent branches in hot
  loops.
- **Respect the hardware cache.** Prefer contiguous arrays over pointer chasing. Keep one writer per
  cache line where threads share data, and pad independent mutable fields or locks to separate cache
  lines so cores do not fight over them.
- **Decode in place.** Design wire and on-disk records so readers inspect fields directly over byte
  slices instead of allocating intermediate objects.
- **Be explicit rather than relying on the optimizer.**
  - Write hot loops as functions of plain values and slices, so the reader can see what they
    touch.
  - When performance depends on the compiler doing something, such as vectorization or
    inlining, check that it did.
- **Measure before and after optimizing.** Every performance claim in a design note is either
  labelled an estimate or backed by a benchmark in the repository.
- **Measure latency without coordinated omission.** Use open-loop arrival-to-completion loads and
  fixed-memory logarithmic histograms through p99.9, p99.99 and max; averages and closed-loop loads
  hide stalls.

### Red flags

Stop and redesign on any of these:

- shallow module
- information leakage
- temporal decomposition
- overexposure
- pass-through method or variable
- repetition
- special-purpose code mixed into a general-purpose mechanism
- an unbounded loop, scan or retry
- a hidden dynamic budget
- conjoined methods: one cannot be understood without reading the other
- a comment that repeats the code
- implementation detail in an interface comment
- a vague name
- a name that is hard to pick
- a function that is hard to describe
- non-obvious code

## Distributed systems

- **State the fault model.** Every component documents which faults it tolerates and which it
  does not. Consider crash, restart, message loss, duplication and reordering, partition, disk
  corruption and clock skew.
- **Correctness never depends on timing,** unless the timing assumption is explicit, bounded and
  modelled. Prefer fencing to leases.
- **Fence every exercise of authority, reads included.** Anything done on behalf of a leader must
  fail once leadership has moved, including operations that never touch the log.
- **Run at your own pace.** Components do not act directly in reaction to external events. They
  queue them, with a bound, and process them in batches on their own schedule. This keeps load
  predictable and makes batching natural.
- **Separate work from waiting.** A background worker exposes a bounded step that returns how much
  work it did, and never hides sleeps inside it. The runner chooses how to idle when a step finds no
  work.
- **Make lifecycles one-way state machines.** Transitions move monotonically (for example,
  `Init` -> `Active` -> `Closing` -> `Closed` or `Stopped`) so a stopped component never wakes back
  up.
- **Use a monotonic clock for durations and timeouts** outside the deterministic core. Wall-clock
  time jumps on adjustments and never belongs in a timeout or retry check.
- **Bound everything that waits or grows:** queues, retries, timeouts, in-flight requests, message
  sizes.
- **Wire and disk formats are contracts.**
  - Version them, checksum them end to end, and pin them with golden vectors.
  - A value that two processes must compute identically, such as a hash or an encoding, uses a
    pinned algorithm. Never use a library default whose output may change between releases.
- **Make retries explicit.** Every operation states what happens when it is retried after an
  unknown outcome.
- **Plan for mixed versions.** During an upgrade, replicas run different versions of the code.
  - A change to a format or to stored bytes takes effect at a point in the log, once every replica
    supports it, and never because one process was upgraded.
  - State how far back each version can read, and whether an upgrade can be rolled back.
- **Give each piece of state one owner.** Sequence numbers, leases and configuration each have
  exactly one authoritative owner. Others hold copies, which they check rather than trust.
- **Simulate deterministically.**
  - Time, randomness, network and disk reach each component through interfaces, so it can run
    under a seeded simulator with injected faults.
  - Core logic has no clock, I/O, threads, global state or unseeded randomness of its own, and its
    iteration order is always defined.

### Storage faults

- **A failed sync is never retried in place.** The state of the data is unknown. Stop, reopen from
  the last durable state and replay.
- **Verify a checksum on every read from disk or remote storage.** On a mismatch, report corruption
  or repair from a verified copy. Never return the data.
- **Running out of space is an expected fault.** Refuse new work before the space needed to recover
  is gone.

### Determinism

Replicas that apply the same log must produce the same bytes. This is a critical quality.

- **Stored bytes depend only on the log and the replicated configuration.** They never depend on
  time, thread order, memory budget, local readers, how work is sliced, or how commits are grouped.
- **Code that decides what is stored cannot reach a clock, randomness or I/O.** Establish this by
  construction, not by review.
- **Anything that changes stored bytes is versioned in the log or the manifest:** formats, limits,
  merge operators and compaction filters.
- **Test it by comparing hashes.** The same log under different schedules, commit groupings and
  crash points must give the same root hash.

## Safety

### Control flow

- **Use simple, explicit control flow, and no recursion.** Every execution must be visibly
  bounded.
- **Split compound conditions into nested `if`/`else`.** Consider every `else` branch explicitly,
  even when it is empty.
  - Exception: a clear conjunction or disjunction of named boolean predicates or simple
    comparisons reads better as one condition, for example `if budget_exceeded || span_exceeded`.
    Name the predicates first, so the condition reads as a sentence.
- **State conditions positively.** For example, `if index < length` rather than
  `if !(index >= length)`.
- **Braces on every `if` that does not fit on one line.**

### Limits

- **Every loop, retry, queue, batch, buffer, scan step and per-record work slice has a demonstrable
  upper bound,** from named constants or the input's length, and it is asserted where the bound is
  not obvious. A loop may end early on the data, as a scan or binary search does, but it cannot
  iterate past that bound. This limits instructions per logical cycle as well as memory, and
  requires every algorithm to state its cost per record: a strict cap or an amortised bound with
  its burst cap.
- **A loop that must never end, such as an event loop, visibly has no exit.** The work in each
  iteration is still bounded.
- **Data and wire formats use explicitly sized integers.** Integers sized by the platform are only
  for in-memory lengths and positions.
- **Every narrowing conversion is checked.** An unchecked one is allowed only where an adjacent
  assertion or a proof establishes that the value fits. Its line carries a comment naming the bound.
- **Arithmetic overflow is a checked error in every build profile,** so plain arithmetic is an
  assertion. Wrapping and saturating arithmetic is written explicitly and commented with why.
- **Index, count and size are different quantities.** An index plus one is a count; a count times
  a unit is a size. Give them distinct names or types, and convert explicitly.
- **Name the rounding of every division:** round up, floor with a comment saying so, or assert
  that it is exact.

### Assertions

Assertions turn correctness bugs into crashes, and they make every test and fuzzer more powerful.

- **Assertions stay on in release builds.**
  - Only checks whose cost grows with the size of a data structure, such as a whole-table scan,
    are limited to debug builds. A fixed-size check stays on.
  - Assertions a verifier has discharged also stay on, as a defence against compiler, hardware
    and specification-to-code mismatches. Remove one from a hot path only when a benchmark shows
    its cost, and record the removal in the assurance table.
- **Aim for two or more per non-trivial function, averaged across each package.**
  - Assert arguments, return values, pre- and postconditions, and invariants.
  - Place them where they earn their keep: at trust boundaries and where invariants are
    established.
  - Assertions that exist only in proofs, and are erased from the compiled program, do not
    count.
- **Pair assertions** for properties whose violation would corrupt state: check them on two code
  paths, for example where data is written and where it is read back.
- **Assert both spaces:** what must hold, and what must not.
- **Split compound assertions:** assert `a`, then `b`, rather than `a && b`, so a failure says which
  one broke.
- **Write implications** as a condition around an assertion: if `a`, assert `b`.
- **Pin layout and constant relationships.** Assert the byte size of high-count and pooled structs,
  alignment and divisibility invariants, and the arithmetic between related constants. Check them
  at compile time where the language allows, or in the first test run, so drift breaks immediately
  rather than a memory budget.
- **Assertions are for our bugs.** Input from outside the process is validated and reported,
  never asserted. Validate external lengths and limits before any assertion that relies on them.

### Errors

- **Handle every error.** Most catastrophic failures in distributed systems come from mishandled
  non-fatal errors.
- **No unchecked unwrapping outside tests and startup.** At startup, a failure names the
  misconfiguration that caused it.
- **A fallback value is a correct answer,** never a way to silence an error.
- **Input from outside the process never crashes it.**
- **A failed assertion aborts the process; it does not unwind.** Recovery is restart or failover.
  Where a failure crosses into another language, the caller checks for it on every call and aborts.
- **Errors are typed values that callers can match on,** not strings. Each one documents whether a
  retry can succeed.
- **Every new refusal or error mode answers two questions:** what happens on 24 equally sized
  replicas—whether all take the same branch, which ones may differ, and why progress continues—and
  what exact caller action clears it. A refusal whose trigger or remedy differs between replicas
  without a stated reason is a defect.

### Memory

- **Allocate at startup, never on the hot path.** Size every buffer from named limits and allocate
  it once. Static sizing does more than cap RSS: it removes runtime growth branches, retry loops,
  fragmentation and untested out-of-memory paths. Prefer an explicit capacity cap sized once at
  startup to grow-and-retry machinery. A prototype may defer this; see "Prototype fast, ship
  proven".
  - Code that must not allocate is prevented from doing so, or a test fails when it does.
  - Other code checks for allocation on hot paths in debug and simulation builds.
- **No allocation stays dynamic by accident.** Every allocation that remains dynamic after startup,
  such as a data-proportional table index, is explicitly budgeted, accounted and documented. This
  includes allocations across a foreign or host boundary. An implicit default or library growth
  policy is a dynamic budget that nobody chose.
- **Pass large values by reference, avoid moving them, and pin their layout.** Assert the byte
  sizes, and the alignment or divisibility invariants, of high-count and pooled types. Silent
  padding or field growth then breaks the first test run instead of blowing up a memory budget.
- **Zero padding and unused buffer space** before a buffer leaves the process or reaches disk.
  Stale bytes leak information and break determinism.
- **Tie each resource's release to its owner's lifetime.** Forgetting to release it should not
  compile. Keep acquisition and release visibly paired.

### Unsafe and foreign code

- **Unsafe operations and foreign calls live only in modules named for their purpose,** for example
  `mmap` or `io_ring`. Every other module forbids them.
- **Every unsafe operation states why it is sound** in a `SAFETY:` comment, and every function whose
  caller must uphold a condition documents it.
- **Verified code contains nothing unsafe.** A proof may rely on an unsafe operation only if the
  operation is semantically inert, such as a prefetch hint. That operation is then listed in the
  trusted computing base.
- **Computational intrinsics are an exception.** Each one needs an assurance entry saying how its
  equivalence with verified code is established.
- **Unsafe modules run under an undefined-behaviour checker.** Where the checker cannot run the
  code (inline assembly, for example), a substitute exercises the callers, and the gap is
  recorded.

## Functions

- **Length: 70 lines of executable code at most.** Proof code does not count.
  - Split only along an abstraction you can name and describe in one sentence without "and".
  - Never cut a function into pieces that must be read together.
  - If no clean split exists, the abstraction is wrong. Rethink it rather than chunking.
- **Shape.** Few parameters, a simple return type, and the substance in the body.
- **Branch in the caller; iterate in small functions.** The caller owns control flow and state
  changes. The functions it calls are pure where possible and have few branches.
  - Example: a replication loop decides which replicas to contact. A checksum function iterates
    over bytes without knowing anything about replication.
- **Hot loops are free functions over plain values, slices and newtypes,** not methods on
  a larger type. The reader and the compiler then see exactly what is touched.
- **Run to completion.** A precondition asserted at the top of a function must hold until it
  returns. In concurrent code, no invariant may be held across a point where the code can wait.
  Re-check after resuming.
- **Swappable arguments of the same type get newtypes or an options struct.**
- **Callbacks go last.** Dependencies, such as an allocator or a tracer, come first, from most
  general to most specific.
- **Return the smallest type that represents every valid outcome and excludes invalid ones:**
  - nothing when there is nothing to report;
  - a boolean for a genuine yes or no;
  - an optional when absence is expected;
  - an enum when the outcomes differ;
  - a typed failure when the caller must handle it.

  Never signal absence or failure with a sentinel value in a return type.
- **Variables.**
  - Declare each in the smallest scope, as close as possible to its use. Compute or check a value
    just before it is used, so it cannot go stale between the check and the use.
  - Keep one source of truth for each piece of state, and never duplicate it.

## Naming

- **Get the nouns and verbs right.** A good name gives the reader an accurate picture of what the
  thing is or does. A name that is hard to choose is a design smell, not a naming problem.
- **Be precise.** Never use `data`, `info`, `handle`, `manager`, `util`, `helper`, `tmp`, `obj`
  or `value` on its own.
- **One concept, one name, everywhere.** Never give one name two meanings, even in different
  contexts.
- **Units and qualifiers come last, most significant first:** `latency_ns_max`, `lsn_snapshot`,
  `bytes_per_page`. Related names then sort and align together.
- **Related names line up.** Prefer unabbreviated pairs of equal length: `source` and `target`,
  rather than `src` and `dest`.
- **Don't abbreviate,** except primitive loop indices in tight arithmetic.
- **Infuse names with meaning.** A name says what something is for, not only what type it has.
- **Nouns compose better than adjectives or participles.** For example, `pipeline` rather than
  `preparing`: a noun takes qualifiers (`pipeline_max`) and reads naturally in prose.
- **Name helpers by what they do.** A helper with no abstraction of its own takes its caller's
  name as a prefix (`append` → `append_flush`). A helper with an abstraction of its own gets its
  own name.
- **Follow the language's naming conventions.** Write acronyms as words (`Lsn`, `Http`).
- **Give distinct quantities distinct newtypes,** such as `Lsn`, `Epoch` and `PageIndex`, so that
  the compiler catches mix-ups.
- **Order for the reader.**
  - Put the most important things first: public interfaces, then their implementation.
  - Within a type: fields, then nested types, then methods.

## Comments and documentation

**Write the interface comment before the code.** If it is hard to write, the design is wrong; fix
the design, not the comment.

**Comments say what the code cannot:**

- intent
- invariants
- units and boundaries
- what a special value means
- why this approach and not the obvious one
- trust boundaries: what a proof or a caller assumes at this point, and why that is safe

**Comments never:**

- restate the code;
- narrate history ("previously", "now", "changed to", "fixed"), which belongs in commit messages;
- name the AI assistants or review tools used to write or check the code, which belongs in pull
  request descriptions.

References to proofs, specifications, formal models and their assumptions are welcome.

**Interface comments** serve a caller who must not read the body. They cover:

- what the item does and what it promises;
- units and valid ranges;
- preconditions;
- what each variant or error means, including whether a retry can succeed;
- cost, when it matters.

Leave mechanisms out unless a caller needs them for safety, memory layout or interoperability.

**Implementation comments** explain why, or describe what a block achieves at a higher
level than its statements.

**Lower or higher level than the code, never the same level.** A useful comment is either more
precise than the code (inclusive or exclusive bounds, units, what zero means) or more abstract
(the idea behind a block). A comment at the same level as the code gets deleted.

**Module docs** state the abstraction the module provides and the decisions it hides.

**Decisions that span modules live in the component's design note,** and the code references them
by heading. A rule that needs explaining in three places has no home; give it one.

**Prefer an assertion to a comment** for any invariant code can check. Comment the assertion only
when it is not obvious why the invariant holds.

**Keep comments next to the code they describe,** and update them in the same change. Reviewers
check the diff for comments the change has made wrong.

**Form.**

- Comments are sentences, with a capital letter and a full stop. End-of-line comments may be
  phrases.
- Every public item is documented, and documentation examples compile.

```text
// Bad: repeats the code, at the same level as the code.
// Increment the retry count.
retry_count += 1

// Good: an invariant the code does not show.
// Segment offsets are u32 because the writer rolls over to a new segment before 4 GiB.
assert offset_in_segment < SEGMENT_SIZE_MAX
```

### Prose clarity

This holds for everything that people read about the system: each README, the documents in `docs/`,
the documentation of public interfaces, and any paper.

- **State the design objective plainly where it matters.** `xf` is built for embedding in distributed
  databases and replicated systems. It puts correctness and predictability above all.
- **Use the simplest word that is accurate:** "use", not "utilize"; "shows", not "demonstrates".
- **Prefer the active voice, and name who or what acts.** "The store deletes the table", not "the
  table is deleted".
- **Cut what carries no information:** filler, and adjectives that sell, such as "robust", "seamless"
  or "blazing".
- **Keep sentences short and direct.** One idea in each.
- **Put the evidence beside the claim:** a measurement, a test, a proof or a link to one.

*The Elements of Style* and *On Writing* explain the reasons. A machine cannot check any of this by
rule. So before a new or heavily changed document lands, have a language model read all of it for
clarity alone, against this list. Fix what it finds, or decide not to, and say in the commit message
that this was done.

## Language use

- **Prefer concrete types; use generics where they remove duplication.** Use dynamic dispatch at
  boundaries where implementations are chosen at runtime. Watch what generics cost in build time and
  code size.
- **Effects are part of the interface.** What a function can touch and how it can fail stay as small
  as possible. A new one is a design change, and is reviewed as one.
- **Hidden costs are visible in review.** In hot paths, avoid copies that allocate, implicit
  conversions that allocate, and iterator chains whose cost is not obvious. A plain loop is often
  clearer there.
- **Code generation only where functions and generics cannot do the job.** Each macro or generator
  is a small language that the reader must learn.
- **Visibility is as narrow as possible.** Make an item public only when it is part of a module's
  interface.
- **Concurrent code never blocks an event loop, and spawns only bounded work.** Channels are
  bounded.
- **Results that must not be ignored are marked so,** and the compiler rejects code that drops them.

## Tests

Tests cover what proofs and checkers do not reach.

- **Test and verification tools are production infrastructure.** Gates, simulators, fuzzers and
  benchmarks have a long half-life. Apply the same bounds, explicit capacities and assertions to
  them as to the store, so a harness bug cannot silently weaken a guarantee.
- **Test through the public abstraction against a simple reference model.** Avoid tests that pin
  implementation details; they break on every refactor and prove nothing new.
- **Test both failure directions.**
  - The failure that breaks correctness.
  - The failure that degrades silently, such as an operation that is always refused. That is
    "safe", but it is still broken.
- **Pin wire and disk formats with golden vectors.**
- **When performance depends on the compiler, a test checks the generated code.**
- **Use mutation analysis** on critical code, and classify every surviving mutant.
- **Design comes first, then tests.** Tests check a design; they do not substitute for one.

### Reproducing failures

- **Every failure replays from a commit and a seed.** A failing run prints both.
- **Per-commit gates use pinned seeds,** so they are repeatable. Scheduled runs use fresh seeds and
  record them.
- **A failure found by a random seed becomes a pinned regression test** in the change that fixes it.

## Observability

- **Core logic returns events; it never logs or counts them itself.** The caller decides where they
  go, and core logic stays deterministic.
- **Keep operational counters always on, wait-free and fixed in memory.** Counters outside the
  deterministic core never allocate, never take a data-path lock and stay readable live even while a
  component is stalled.
- **Every bounded resource reports how full it is,** and every background task reports how far
  behind it is. Lost progress must show before it hurts.
- **An error report names the operation, the position in the log and the object involved.**

## Formatting

- **Use the standard formatter,** and never fight it.
- **Lines are at most 100 columns. Indentation is 4 spaces.**
- **To wrap a signature, call or literal, add a trailing comma** and let the formatter lay it out.

## Dependencies and tools

- **Every dependency is a risk:** to supply-chain security, safety, performance and build time.
  - Core packages have no runtime dependencies.
  - Any other dependency is justified in writing where it is declared.
  - Verification-only dependencies that leave no code in the shipped binary are exempt.
- **Keep a small, standard toolbox.** Fewer tools that everyone knows beat many specialised ones.
  Scripts are written in the project's language, not shell, so they are portable and type-checked.
  The exception is thin glue that drives the operating system for a test, such as mounting a faulty
  file system. It may be shell or Python, and it only sets up and runs. What passes or fails is
  decided in the project's language.
- **Tools serve these rules.** TOOLCHAIN.md records which tool fulfils which rule for which layer.
  - When a better tool appears, adopt it.
  - When a tool cannot express a rule, replace the tool; never weaken the rule.
- **Compiler warnings are errors,** at the strictest setting.

## Version control and review

- **Commit messages explain why a change was made.** The history of the code lives there, not in
  comments.
- **Every commit passes every quality gate.** Stacked changes must pass at each step, not just at
  the tip.
- **Keep changes small and focused.** A reviewer must be able to hold one change in their head.
- **Reviewers read for design as well as defects:**
  - Is the module still deep?
  - Has information leaked?
  - Are the comments still true?
