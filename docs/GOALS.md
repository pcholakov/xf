# `xf` goals

**Objective:** An embedded, deterministic ordered key-value store under an external log for
distributed databases and replicated systems. The first target is Restate's partition store.

**Non-goals for v1:** full RocksDB compatibility, an internal write-ahead log, transactions inside
`engine/`, multiple key spaces per store, range deletes, custom key order, or any write outside
the log.

## Four-number change scorecard

Score every performance change on:

1. throughput on NVMe and EBS;
2. tail latency (p99, p99.9, max — open-loop);
3. peak RSS;
4. net lines of code and new state added.

Reject speedups whose complexity or tail-latency cost outweighs steady-state gain, or that regress
`compare/` throughput by more than 2% or raise 24-store RSS without an explicit decision.

## Enduring aspirations

Live numbers live in [`compare/summary.tsv`](../compare/summary.tsv),
[`compare/ledger.tsv`](../compare/ledger.tsv), and [`docs/STATIC_MEMORY.md`](STATIC_MEMORY.md);
this table sets the durable bar `xf` aims to meet and hold.

| area | aspiration | how to measure |
|---|---|---|
| **Correctness & determinism** | Replicas fed the same log reach byte-identical roots across hosts, schedules, and crashes; zero data loss once published. | `blood test`, `disk/tests/`, `proof/run.sh`, [FAULTS.md](FAULTS.md) |
| **Steady throughput & efficiency** | Match or beat RocksDB on NVMe and EBS in steady state, with lower CPU and lower write amplification. | `compare/ledger.sh`, `compare/measure.sh` |
| **Tail latency & multi-store isolation** | Keep open-loop p99 flat under concurrent multi-partition load: no write stalls, no global lock cliffs, bounded ordinary (~2 ms) and checkpoint (~100 ms) pauses. | `compare/` (`rate=1000`, `p24`), `trial/` |
| **Bounded, dense node memory** | Enforce hard, accounted node-wide budgets with compact per-store reservations so dense multi-partition hosts stay predictable inside tight memory limits. | [STATIC_MEMORY.md](STATIC_MEMORY.md), `compare/` (`p24`) |
| **On-disk footprint & compression** | Stay close to RocksDB on file size and compression CPU so working sets fit in the OS page cache while keeping stored bytes deterministic. | `compare/`, `trial/` |
| **Endurance & leak ceilings** | Zero memory leaks, zero orphan files, and zero open-deleted handles over sustained multi-cycle runs. | `trial/soak/small.sh`, `trial/soak/limits.tsv` |
| **Replicated-host fit** | Drop-in fit for Restate's partition store: exact read parity, equal cross-replica roots, and live partition movement via exports. | [DESIGN.md](DESIGN.md#milestones) |

## Milestones

Each milestone answers one go/no-go question ([DESIGN.md](DESIGN.md#milestones)):

- **M1–M2.5:** Standalone `engine/`, `disk/`, Rust crate, and Restate fit audit.
- **M3:** Run `xf` beside RocksDB in Restate's partition store and verify exact read parity across
  replay and restart.
- **M4:** Three Restate replicas reach equal root hashes; configuration and operator versions
  change through log records.
- **M5:** Live partition move via exports, plus dense mostly quiet stores (hundreds to 1,000 per
  node) within a fixed memory budget.
- **M6:** Overflow deepest levels to object storage, backed by a checked shared-table deletion
  model.

## Speculative parking lot

Do not start ideas in [DESIGN.md](DESIGN.md#speculative-near-future) or cold-index caching in
[STATIC_MEMORY.md](STATIC_MEMORY.md) unless their `worth it if` trigger fires.
