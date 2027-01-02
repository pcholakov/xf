# `xf`: design note

This is the design of 0.0.8. Style: [STYLE.md](STYLE.md). Tools: [TOOLCHAIN.md](TOOLCHAIN.md). The
engine (M1), its files (M2) and exports to a directory are built. So is a [Rust
binding](#from-rust), with transactions. Object storage is not built.

## Summary

`xf` is an embedded, ordered key-value store. It runs under a log that the caller owns, such
as a replicated log, and turns log records into immutable tables on disk.

- **Deterministic.** Replicas that apply the same records hold byte-identical tables. Comparing one
  hash shows whether two replicas agree.
- **No write-ahead log.** The caller's log is the only one. After a crash the caller replays the
  records since the last durable root.
- **Checkpoints are cheap.** A root is a small manifest that names immutable tables by the hash of
  their content. Checkpoints, exports and new replicas all use that one mechanism.
- **Old data overflows to object storage.** The aim is for the deepest levels to live there once,
  for all replicas. A new machine fetches a manifest, downloads the small upper levels, replays the
  end of the log, and reads the rest on demand.
- **No write stalls.** Compaction runs in small slices on a schedule set by the log. Each cycle has
  a fixed budget, so work cannot pile up and then block writes.
- **Merge operators and compaction filters are supported,** because Restate depends on both.

The first use to aim for is Restate's partition store, which runs RocksDB under its own log today.
Full RocksDB compatibility is not a goal.

**The guiding principle: replicas must converge.** Where that costs convenience, we pay it. The API
should not offer a way to make replicas differ, and an operation that could do so is left out until
it has a safe form.

## Scope and terms

One store holds one partition: one ordered key space, one writer, any number of local readers.

| term | meaning |
|---|---|
| LSN | `u64` position of a record in the caller's log. LSNs strictly increase; gaps are allowed. Zero precedes every record. |
| record | One log entry: an LSN and a batch of writes, applied atomically. |
| entry | What a table or memtable holds for a key: a value, a delete, or a merge operand. |
| operand | An argument to the merge operator, waiting to be combined with an older entry. |
| memtable | The in-memory, sorted writes of one cycle. *Active* while it takes writes, *frozen* after. |
| table | An immutable, sorted file of blocks. Its name is the BLAKE3 hash of its index and footer, and the index has the hash of every block. |
| flush table | The frozen memtable written as a table. |
| level | A set of tables whose key ranges do not overlap. Level 1 is the newest. |
| manifest | The list of a root's tables, with its LSN, configuration, and format and operator versions. |
| root | The state a manifest describes. The *root hash* is the BLAKE3 hash of the manifest. |
| cycle | The run of records between two roots. Its end depends only on the records. |
| define, publish | A root is *defined* when its content is fixed, and *published* when it would survive a crash. |
| `lsn_durable` | The LSN of the newest published root. |
| export | A copy of a published root in a directory of its own: its manifest, and the tables it names. |
| import | To make a new store from an export. |
| hold | What keeps a published root's tables from being deleted while they are exported. |
| checkpoint record | A record that asks for the cycle to end after it. |

**Out of scope for v1:** transactions in the engine (the Rust binding has [its
own](#transactions)), several key spaces in one store, range deletes, values stored
apart from keys, custom key order, and any write that is not in the log.
[TENANTS.md](TENANTS.md) says how tenants and large values could come later, and why encryption is
mainly the job of the layers above.

## Guarantees

1. **Determinism.** Two stores created with the same configuration that apply the same records
   define the same roots, with equal root hashes. Commit grouping, thread timing, memory pressure,
   local readers, crashes and restarts do not change them.
2. **Reads.** A read returns the result of applying every record up to its snapshot, in order, then
   the filter. It does not depend on what compaction has done.
3. **Recovery.** After a crash, opening the store gives the newest published root. Replaying the
   records after `lsn_durable` gives the state an uninterrupted store would have.
4. **Snapshots.** A snapshot's contents never change, and holding one never changes a root.
5. **Corruption is reported.** A read never returns data whose checksum does not match.
6. **Bounded work.** No cycle merges more than `config_cycle_work_max` bytes in compaction, and it
   reads each input once. No record causes more than its share of that or `config_record_ahead_max`
   bytes, whichever is more, unless it is a checkpoint record. Entries are merged whole, so each
   half may add the last two: at most twice `record_bytes_max`. During the first sixteenth of a
   cycle, a record writes its share of the last cycle's memtable instead.
7. **Progress.** If the caller supplies a checkpoint record, every record up to it becomes durable
   without further writes, provided storage keeps working.

## What the caller must provide

1. **One ordered log.** Records arrive in LSN order. Only committed records are applied, because the
   store cannot undo one.
2. **Retention.** The caller keeps every record after `lsn_durable`. Trimming to the applied
   position instead loses data (see `engine/tests/log_contract_tests.blood`). A record must also be
   durable in the log before it is applied, or a power loss can leave the store ahead of its log.
3. **Record boundaries.** The caller may commit many records together, but passes each one
   separately. Otherwise replicas that group commits differently would end cycles at different
   records.
4. **Checkpoint records.** A log that may go quiet needs one now and then. Without it, the last
   records never become durable and the log can never be trimmed. It must be a log record, not a
   local call, so that every replica ends the cycle at the same place.
5. **One set of operators.** Every replica runs the same merge operator and filter versions. A
   change takes effect through a log record; see [Configuration](#configuration-and-versions).
6. **Every write in the log.** Maintenance and migrations included. Anything that must commit
   together with partition state is part of it, and goes through the log: a backfill's output, the
   marks it leaves on other rows, and its progress. Only state that is independent of the partition
   and local to one node may live outside, in a store of the caller's own.

### Fault model

[FAULTS.md](FAULTS.md) says what the store promises about files, the rules that make it true, and
how each fault is handled and tested. In short: `apply` returns before a record is durable; only
`lsn_durable` promises survival. The store opens at a root it published or refuses to open, and
never serves wrong data. A failed sync stops it. A disk that lies about a sync can make it refuse to
open, but not lose records silently.

A merge operator or filter that is not deterministic is not tolerated. Comparing root hashes detects
it.

## How it works

### Two packages

- **`xf`,** in `engine/`, is the engine: a state machine that takes log records and defines
  roots. It has no clock and no I/O of its own, so nothing outside the log can reach a root.
- **`xf.disk`,** in `disk/`, keeps that state machine on a disk. It holds the files, the lock, the
  order of publishing, recovery and exports. All of [FAULTS.md](FAULTS.md) is about this package.

They meet in two places:

- **Tables.** The engine writes a table in pieces while it is built, and reads it back through the
  service `TableFiles` — one block at a time for point lookups and cached scans, and in whole-block
  sequential chunks up to 256 KiB during compaction. It has calls to start a file, add to it, name
  it, and read part of it. The engine names tables by their hash and checks every byte it reads, so
  the service can fail but cannot change a result. The signatures show that the engine asks for
  nothing else.
- **The root.** After a cycle ends, `Store.unpublished` returns the manifest to store. Once it is
  durable, `Store.mark_published` says so. A record that would end the next cycle before that fails
  with `RootWaiting` and is not applied, so the engine never waits.

*Considered instead:* an engine that hands finished tables over with the root, and does no I/O at
all. We built that first. But a cycle can rewrite gigabytes, and all of it stayed in memory until
the root was published.

*Also considered:* a service to call when a root is ready. It would save the caller a step, but
publishing is where durability is decided, and it is easier to check when it stays in one place.

### One cycle

```text
cycle n      records → active memtable n → (cycle ends) → frozen memtable n
cycle n+1    1st sixteenth: frozen memtable n → flush table n, which defines root n
             rest of half:  flush table n → L1,   L2 → L3,   L4 → L5
             second half:   L1 → L2,   L3 → L4
```

1. **Apply.** Each record goes into the active memtable.
2. **Compact.** Meanwhile the store compacts the tables named by the previous root, including its
   flush table. It never compacts the memtable that is taking writes. Work is done in slices after
   each record.
3. **End.** The cycle ends after the first record at which any of these is true:
   - its records have written `memtable_bytes_max` bytes, where each entry counts for its key, its
     body and 26 more;
   - the cycle has `cycle_records_max` records;
   - the record is a checkpoint record.
4. **Define.** The memtable freezes. It and the cycle's compaction outputs are the contents of a new
   root. The root is defined, with its hash, once the memtable is written as a flush table. That
   happens over the first sixteenth of the next cycle, or at once after a checkpoint record. A
   checkpoint that is [sealed](#records-that-do-not-wait) leaves it to a helper instead.
5. **Publish.** The tables were written and synced when they were built. Sync their names, then
   write the manifest.

The next cycle starts at once, but its compaction waits for the flush table. If the cycle reaches
its end before the last root is published, that record has to wait. The cycle still ends at the same
record. At most one root is ever waiting, which bounds memory, disk use and replay.

**Bytes received** counts every write, including one that replaces an earlier write in the same
cycle. It therefore depends on the records alone, and it also bounds the memtable's memory.

### Stores that take turns

Partitions that get records at the same rate end their cycles at the same time. Then all stores on a
disk flush at once, and wait for each other. So a store can start its first cycle part of the way
through, and end it sooner. Every later cycle is whole. While the rates stay equal, the stores then
end their cycles one after another.

`Config.staggered(partition, partitions)` sets this up. Of 4 partitions, number 0 ends its first
cycle after a quarter of either limit, bytes or records. Number 1 does after half, number 2 after
three quarters, and number 3 after a whole cycle, as a store does that is not staggered.

- **Replicas still agree.** `Config.first_cycle_from` is the head start, in steps of 1/65,536 of a
  cycle. It is part of the configuration, and so of the manifest and the root. No clock, random
  number or other store has a say. So every replica of a partition must be created with the same
  `partition` and `partitions`. `partitions` counts them all, not those on one host.
- **A replay ends the same cycles.** Only cycle number 1 starts ahead. A store that crashes before
  its first root opens at the empty root, and so in cycle 1 again.
- **No bound changes.** The memtable's limit is the same, and the first cycle only ends below it.
  Each record moves the cycle as far as it does in a whole one. The first cycle has no compaction to
  do, since the root before it is empty.
- **The default is no head start.** A store that is alone on its disk gains nothing from one.
- **What ends it:** rates that differ, which move the stores apart or together by chance, and a
  checkpoint record that all partitions get at the same time. Every partition then starts a whole
  cycle together. A host that logs checkpoints on a timer should spread them over the partitions,
  too.
- **What it refuses.** `staggered` fails with `ConfigError.TooLarge` if `partition` is not below
  `partitions`, or if there are more than 2^32. That depends only on the numbers passed in, so all
  replicas get the same answer, and no store is made. The caller clears it by passing the right
  numbers. A head start of a whole cycle cannot be written: the field has 16 bits, so spacing is
  best-effort when `partitions` approaches `cycle_records_max` or exceeds 65,536.

*Considered instead:* ending the first flush at a time, or when the disk is idle. Replicas would then
end cycles at different records, and have different roots.

### Choosing what to compact

A cycle has two halves. The first merges the previous cycle's flush table into level 1, and moves
data from each even level into the level below. The second does the same for odd levels. No level is
both a source and a target in the same half, so the jobs in a half are independent.

`plan` is a pure function of the manifest, the half and the keys in the flush table:

- **Flush table:** each level 1 table owns the keys after the previous table's last key, up to its
  own last key. The final table also owns everything after it. The flush is merged only into tables
  that own at least one of its entries, so a cycle with few writes rewrites few tables. The flush
  is divided while it is written. After opening a store, it is read back for this.
- **Other levels:** while a level holds more than it should, choose tables to move down. Take those
  with the fewest overlapping bytes below them per byte of their own. Break ties by lowest key.
  Neighbours go together until they have half the bytes of the largest possible table, so in the
  preset a full table goes alone. Small tables that each went alone could all overlap the same large
  one, and each would pay for it. The budget would then run out before the level had shed what it
  receives.
- **Limits** apply to a level's bytes and to its table count, so many small tables cannot build up.
  The deepest level has no limit.
- **A level's share.** A level should hold no more than its share of the levels below it. Each of
  those gives a share: its bytes, divided by the growth factor once for each level that it is
  further down. The largest one counts. It is never below level 1's limit or above the level's own.
  Without it, a store of 2 GiB may keep 1 GiB of deletes and new values in level 2, and everything
  they hide in level 3. A level far above its share gets there over several cycles, each of which
  aims to move `config_shed_bytes_max` out of it.
- **Why not only the deepest level's share.** That was the rule through format `XFM6`. When a store
  put its first small table into a new deepest level, the share of every level above fell to level
  1's limit. Compaction then emptied levels that were the right size for the data. In the small
  soak, a checkpoint wrote 27% more for it.
- **Budget:** one job stops choosing tables before it would exceed `config_level_work_max`.
- **A store that outgrows its levels** is planned with a larger growth factor: the smallest one that
  gives the deepest level room for what it holds (`config_grown_for`). The limits of the levels
  between, their shares and the budget follow from it. So the deepest level stays in proportion to
  the one above, and the argument under [Pacing](#pacing) holds at any size. The manifest keeps the
  configured factor, and the larger one is worked out from the tables each time.
- **Move without rewriting** when a table overlaps nothing below. A table moving to the bottom must
  also hold no deletes and no operands, because those are resolved there.

Comparisons use integers only.

### Merging

`merge` is a pure function of its input tables, the operators, and whether the output is the
*bottom* for its keys. It is the bottom when no deeper level overlaps the job's key range.

For each key, entries combine from oldest to newest:

| older | newer | result |
|---|---|---|
| anything | value | the newer value |
| anything | delete | delete |
| value | operand | `apply(value, operand)` |
| delete | operand | `apply(none, operand)` |
| operand | operand | `combine(older, newer)` |

At the bottom, what is left is resolved: a delete disappears, and an operand becomes `apply(none,
operand)`. The filter then sees each remaining value and may drop it.

Outputs are cut into tables by encoded size, while they are written. A table ends at the target
size, unless the job has less than half of that left to read for this part of the key range. The
rest then goes into the same table, so that small tails do not build up. If the merge drops much of
that input, the last table can still be small.

### Pacing

The last cycle's memtable is turned into tables while the first sixteenth of a cycle's limit is used
up, each record doing its share. The root that this defines is there from a fixed record on, so
replicas define it at the same one. Compaction starts then, and has the rest of the first half. There
is one exception: with `EnvConfig.shared_memtables`, a store that needs the memory of that memtable
finishes it early. The root is the same, and names the same LSN.

Each half's outputs become visible at a fixed record. For the first half, it is the first record at
which the cycle has used half of either limit, bytes or records. For the second half, it is the
record that ends the cycle. A cycle that ends early makes both visible, in order, at its last
record. Doing the work sooner changes nothing. If it is late, the record that reaches that point
waits for it.

After each record, the store does enough work to keep the fraction of the half's job completed at or
above the fraction of the half that has passed. A checkpoint record that arrives early makes the
store finish both halves at once. That is the longest pause, and one cycle's work bounds it.

So that a checkpoint finds less to do, the store works ahead: it goes twice as fast as it must, and
has usually compacted everything once little more than half of the cycle has passed. A record reads at most
`config_record_ahead_max` bytes this way, 1 MiB in the preset.

Working ahead goes from the first half into the second. The second half's plan depends only on the
first half's outputs, so it is made as soon as they are written. They stay invisible until their
record, and the store holds on to them until then.

**Why this rules out stalls.** RocksDB stalls when compaction falls behind and a limit is reached.
Here a level must shed in each cycle what it received in the last one, and the budget is large
enough for that whatever the keys are. No cycle exceeds its budget, which an assertion checks. That
the budget suffices is proved in [`proof/budget.lean`](../proof/budget.lean) for every configuration
that `validate` accepts:

- While a store does not shrink, levels 1 to *n* together end a cycle with at most the sum of their
  limits, plus one flush for each two of them. The deepest level has no limit.
- A store that outgrew its levels and then shrinks has lower limits than before, and gets down to
  them over time. Its levels stay below a bound that follows from the largest growth factor it had.

The same file proves how much compaction one record waits for: `config_record_work_max`. That is what
falls due with the record, or what it may do ahead if that is more, and two entries. `apply` asserts
it for every record. A record's share follows from what it costs of the cycle, where each entry
counts for its key, its body and 26 bytes. In the preset, a cycle advances in steps of 512 such
bytes. When no earlier compaction is waiting to catch up—such as after a helper returns an
unfinished loan—a record that costs up to 3,584 takes at most 7 steps and reads 9.4 MB at most, of
which 8.4 MB allow for two entries of the largest size. From 8 steps on, each step adds 143 KB. Many
tiny entries cost far more than their `record_bytes_max` bytes say: 333 empty ones are 2,997 of
those, but cost 8,658. That is up to 17 steps, and 10.8 MB. A checkpoint, or the first record after
an unfinished loan returns, can have the rest of the cycle's due work to do.

Tests also find that no level ends a cycle over its limit by more than `config_shed_bytes_max`. That
is tighter than what is proved.

### Lending the work out

A caller can have the tables made on another thread. `Store.lend` hands out what comes next: a
memtable on its way into tables, or one half of a cycle's compaction. `Loan.advance` does some of it,
on any thread, and `Store.take_back` returns it.

- **It also publishes the root that waits,** before anything else, so that the caller does not have
  to call `publish` and wait for its syncs. The store notices when it applies the next record. So
  the caller asks for a loan after each record, not before the next, which may be long in coming: a
  checkpoint record before a quiet log has to become durable by itself.
- **It cannot change a root.** What a loan writes depends only on what it began with, and becomes
  visible at a fixed record. If it is not back by then, `is_waiting` says that this record has to
  wait. Records, reads and publishing go on meanwhile, and a replica without a second thread gets
  the same bytes.
- **Waiting for a slow helper is spread over the records.** `is_waiting` also holds back a record
  when the loan is behind a schedule that ends where the store needs it back. So a store that gets
  records faster than its helper can work slows down, and does not stop for a whole loan at once.
- **There is one loan at a time,** because each piece of work starts from the results of the last.
- **A store that has lent work no longer works ahead by itself.** It does what is due if the caller
  stops lending. The helper is as far ahead as it can be, so a checkpoint finds less left to do.
- **The two threads take turns at the disk,** which keeps [FAULTS.md](FAULTS.md#rules) rule 2 true
  as it stands. So a caller that does call `publish` can wait for one sync of the helper.
- **It deletes the files that nothing needs,** once it has published its root. Records delete one
  each as well, while the helper is not syncing. `notice_published` never deletes any, so asking how
  far a store has got never waits for the disk.
- **A table that a loan makes is claimed before it has its name,** because an older table with the
  same contents may be about to be deleted.

### Records that do not wait

A checkpoint makes its own tables, and a record waits for a loan that is late. On a slow disk either
can take a second. A thread that serves many stores cannot wait that long, so it has two other ways
to apply a record.

**A seal is a checkpoint that does not wait for its tables.** `Record.is_sealing` ends the cycle, and
leaves the frozen memtable to the next loan. Once that is back, the next `lend` defines the root, and
the loan that it gives publishes it.

**A log that goes quiet after a seal needs no other record, but it does need calls.** The helper
cannot start the next loan itself. So the root becomes durable only if the caller keeps calling
`lend`, or in Rust `Store::progress`, which takes back what the helper has finished and lends what
comes next. It takes at least two such calls: one after the tables are made, and one after the root
is published. If nobody lends, as in Rust without a helper, `progress` alone never makes a seal
durable. Later records then do the work. `Store::seal` avoids that: without a helper, it applies a
checkpoint that makes its own tables, and `Store::publish` then makes the root durable.
`Store::try_seal` does not, so start a helper before you use it.

- **It changes no root.** The log says that the record is a checkpoint, and that alone ends the
  cycle. Each replica may seal or not. The flush reads only the frozen memtable, so records that come
  meanwhile do not get into the root. Without a loan, the next records make the tables, as after a
  cycle that filled up.
- **It changes no budget.** After an ordinary cycle, the root is defined a sixteenth into the next,
  and compaction starts then. After a seal it may start sooner, as after a checkpoint, and has the
  same work to do in more time. If the flush is late, records wait for it at the same sixteenth.
- **It still waits for the cycle's own compaction,** and for the flush and the root of the cycle
  before. A helper is usually long done with these. It is not when cycles end in quick succession,
  or when the disk is slower than the records need. A seal that is only tried does not wait.

**`try_apply_record` applies a record only if no file has to be used first.** It declines if the
record would wait for a loan, if the store has tables of its own to make or to read, or if a root has
to be published first.

- **A record that is declined is not applied.** The applied LSN, both roots, the durable LSN and all
  keys and values are as before, in `xf` and in `xf.disk`. Snapshots can have expired: if tables
  exceed their budgets, the store lets go of its own before it looks for slabs, as `apply_record`
  does. Otherwise [two stores could wait for each other for good](STATIC_MEMORY.md#23-memtables-that-stores-share).
- **`Store::try_apply` in Rust does more than that.** It first takes back what the helper has
  finished, and lends out what comes next, as `progress` does. Otherwise it would decline records for
  work that is done. So while it returns `Ok(false)`, the root of earlier records can be defined, or
  become durable, and snapshots can expire. The record itself is still not applied.
- **A flush that is done holds up no record for good.** Its root normally waits for a fixed record. If
  a record needs only the memory of that memtable, `try_apply_record` defines the root itself, which
  uses no file. If the record needs compaction too, it is declined, and the next `lend` defines the
  root and lends that compaction out. Either way the root is the one that `apply_record` would have
  defined for this record.

**A seal can be tried as well.** In C that is `XF_APPLY_TRY_SEAL`, and in Rust `Store::try_seal`. The
engine has no separate call for it, only `try_apply_record` with a record that `is_sealing`. A
caller that holds a lock around the store can then let go of it between two tries.

- **It goes in only when nothing of the cycle before is left.** The end of a cycle needs the last
  root to be published, and both halves of the compaction to be done. Each of these is the
  helper's, so until then the seal is declined.
- **A flush that is done always declines it,** also if the compaction after it is empty. The root of
  that flush still has to be published, which takes a sync. The try marks the root as due, and the
  next `lend` defines it and lends out what follows.
- **It is not declined for good.** Each `lend` after that gives out the next piece: the flush, then
  the two halves, with the root published beside the first of them that is lent. After those the
  seal goes in, as long as no other record ends a cycle first.
- **It changes no root,** for the reasons above. A checkpoint that is not a seal makes its own tables,
  so `try_apply_record` always declines that.

A caller could work out most of this from `Config` and the sizes of its records. But an opened or
imported store has the `Config` that it was made with, and memory and loans depend on other threads.
Only the store knows.

- **What happens on 24 replicas of the same size?** Declining is local. A replica with a slow disk
  declines records that the others take, and no root changes, because the same record goes in later.
  If all have the same slow disk, all decline at about the same time, and their logs grow until the
  helpers catch up.
- **What clears it?** The helper, once it is done: call `progress` and try again, also for a seal. Or
  call `apply_record`, which waits. A store that never lends has to do that, since nobody else does
  its work. `MemoryFull` is not a way of declining. It means that waiting for this store's own work
  would not help, and [STATIC_MEMORY.md](STATIC_MEMORY.md#23-memtables-that-stores-share) says what
  does.

*Considered instead:* a call that ends the cycle without a record. Replicas would end cycles at
different records, and get different roots.

The engine starts no thread itself. In Rust, `Store::start_helper` does.

### Reads

A read looks in the active memtable, then the last cycle's writes until they are in level 1 (the
frozen memtable, or its flush table once written), then each level, newest first. It stops at the
first value or delete, and combines any operands found on the way. Reads also apply the filter: a
value that `keep` rejects reads as absent. When compaction drops it is therefore never visible.
Table indexes and filters stay in memory, so a lookup reads at most one block from the flush table
and one per level, and mostly none from a table that lacks the key.

Blocks that reads use stay in a shared cache (`engine/cache.blood`, `engine/cache_shards.blood`).
One `Env` bounds its cache with `EnvConfig.cache_bytes_max`, which `Env.resize_cache` can change at
runtime; table metadata can borrow from it. A store with a private `Env` uses
`LocalOptions.cache_bytes_max` for that budget. Each block is held under its hash, so the cache
cannot return the wrong block, even after a table was deleted and built again. The policy is
S3-FIFO: blocks used only once, as in a scan, leave soon and do not push out the ones that are used
often. Compaction leaves the cache alone.

A scan needs a block of every level before it can return the first pair. So before it reads, it looks
up the next two blocks of each level in the cache, and tells the disk which of them are missing
(`TableFiles.expect`). The disk then works on all of them while the scan waits for the first. This
is only a hint. The scan still reads and checks every block itself, so a hint that is lost or fails
costs time and nothing else. A point read asks for nothing ahead, since it often ends at the first
level that has the key.

*Considered instead:* a cache below `TableFiles`, which the engine would not know about. It would be
simpler, but it would hold bytes before anyone checked them, so one bad read would keep coming back.

A store also keeps the files of tables open between reads, up to `LocalOptions.open_files_max`
(`disk/open_files.blood`). The preset keeps 64, which a process with many stores has to multiply by
their number, and compare with its limit on open files. A file that is deleted takes up space until
it is closed, so deleting a table also closes its file.

A snapshot is an LSN, that cycle's memtable, the frozen one if it is not in tables yet, and the set
of tables visible at that LSN, the flush table included. The memtable keeps every version of a key,
so a snapshot reads the newest version at or below its LSN. Once the frozen memtable is in tables,
the snapshot reads those instead. Old memtables and tables stay until no snapshot needs them. That
takes memory and disk space, so `LocalOptions` limits both. Once snapshots keep more, the oldest
ones fail with `SnapshotTooOld`. [Concurrent readers](#concurrent-readers) says how other threads
use them.

### Tables and blocks

`engine/table.blood`, `engine/block.blood` and `engine/filter.blood` give the layout byte by byte. A
table is a run of blocks, an index, a filter and a footer.

- **A read fetches one block.** The index gives each block's place, its hash, and a key at or
  before everything in it.
- **A table is named by the hash of all that follows its blocks.** The index has every block's hash, so the
  name still covers the whole file. One block can be checked against the name without reading the
  rest, which also catches a sound block read from the wrong place.
- **Keys share prefixes within a block,** and every 16th entry starts afresh so that a search can
  begin there.
- **Budgets count entries at a fixed size,** nine bytes plus key and body, not what they take in the
  file. Bounds then depend on the records alone, and not on how well keys compress. Only the end of a
  cycle counts 26 bytes instead of nine, since it bounds memory, where an entry takes more.
- **A block ends before the entry that would take it over `block_bytes_target`.** The size is that in
  memory, with the restarts. An entry that is too large for any block has one of its own. So reads
  of ordinary entries never unpack more than the target. Until `XFT3`, a block ended after the entry
  that reached the target, and could be larger by almost that entry.
- **Blocks are compressed,** in LZ4's block format, unless that saves less than an eighth. Replicas
  must store the same bytes, so the compressor, `engine/compress.blood`, is part of the engine, and
  a change to what it makes is a change of the format. Hashes cover the compressed bytes, so damage
  is found before anything is decompressed. The original is gone by then, so an error in the
  compressor would lose data. That is why the builder decompresses each block and compares, before
  it drops what it had.
- **A filter tells which keys a table does not have,** and stays in memory with the index. It is the
  split-block Bloom filter of Parquet, with 12.8 bits for each key: a block of 256 bits for 20 keys.
  About one absent key in 250 passes. Until `XFT4` it had ten bits, and one in a hundred passed.
  Scans do not use it.
- **A block is checked from end to end once,** when it is read from the file, and is kept in memory
  decompressed. A read then goes to the right restart and decodes only the entries it needs.
- **There is one way to write a run of entries,** so equal contents have equal names.

*Considered instead:* naming a table by the hash of its bytes, and checking a block with BLAKE3's
own tree. The name would not depend on the layout. But BLAKE3's tree has leaves of 1 KiB at fixed
offsets, and blocks end where entries do. Blocks would need padding to line up, and the inner nodes
of the tree would have to be stored in any case.

*Also considered:* a short checksum after each block, as RocksDB does. It finds flipped bits, but a
stale or misplaced block has a checksum that matches.

*Considered instead of LZ4 in Blood:* the LZ4 or Zstandard library, at a fixed version. Zstandard
makes smaller files. But the engine asks nothing of the world outside it but files, and a library in
C would join the trusted computing base. Another version of it may also make other bytes.

### Recovery

Opening a store:

1. Read the newest visible manifest and verify its hash.
2. Compare its LSN with the caller's log. Refuse to open if the log was trimmed past it.
3. Read the index of every table it names, which shows that the table is there and not cut short.
   Blocks are checked when they are read.
4. Publish the root again. A manifest can be visible after a failed sync and still not be on disk.
   A small file reserves the space for this, so that it works on a full disk.
5. Delete every table file it does not name. A leftover may be torn even though its name is right,
   so it is never trusted.
6. Return the store and `lsn_durable`. The caller replays from the next record.

`xf.disk.Store.open` does this. The order of the steps matters: [FAULTS.md](FAULTS.md) says why.

There is no other recovery path. A half-finished compaction is discarded, and replay repeats it with
the same result.

### Deleting tables

A table may be deleted only when nothing needs it. It is needed while any of these names it: the
published root, the newest defined root, the cycle in progress (tables visible now, and outputs
still being built), a hold, or a snapshot. Deleting at *define* rather than *publish* would lose
data in a crash; `engine/tests/root_lifecycle_tests.blood` finds that in 12 steps.

A deleted table can come back under the same name, because the name is a hash of its content. So the
store checks again, just before it deletes a file, that no new table has taken the name.

This rule covers one store's own directory. Deleting from storage shared by several machines needs
[a protocol of its own](#deleting-shared-tables). Until it is designed and checked, nothing is
deleted from shared storage.

### Exports

`Store.export` takes a hold on the published root. `Export.copy_to` then copies the root to a
directory: first the tables that the newest export there does not name, then the manifest. It may
run on another thread while the store goes on. `Store.import` makes a new store from an export, and
the caller replays the rest of its log. `disk/export.blood` has the code and the layout of the
directory, and [FAULTS.md](FAULTS.md#exports) has the rules.

- **An export is named by its root.** The caller keeps the root that `copy_to` made durable, and
  passes it to `import`, which checks every byte against it. So the directory needs no pointer to
  the newest export, and nothing in it ever changes. `exports_in` lists what is there.
- **A hold does not expire,** unlike a snapshot, because copying a store that was begun should end.
  A store allows one hold at a time. So a slow or forgotten export costs at most the size of
  one root in disk space. It never changes a root.
- **Only the newest export vouches for tables that are there.** Another table may be a leftover that
  never reached the disk. Reading the manifests of all exports would find a few more tables to
  share, but would take longer with every export.
- **Nothing is deleted from the directory,** as [Deleting tables](#deleting-tables) says. The caller
  can delete the whole directory and start another one.

*Considered instead of a hold:*

- *A snapshot.* It expires once snapshots keep too much, and it keeps a memtable that an export does
  not need.
- *Hard links to the tables in a directory of their own,* as RocksDB's checkpoints do, and Restate
  with them. The store would not need to know about exports, and a hold would survive a restart.
  But a crash leaves the links behind, to be found and deleted, and the target could still not be
  another file system.
- *No protection, and starting again when a table is gone.* Tables that were copied would not be
  copied again. But a store that is busy enough would never finish an export.

*Considered instead of one directory with many exports:*

- *A directory for each export.* Deleting one is simple, but nothing is shared, and sharing is the
  point.
- *One manifest that each export replaces.* The tables of the one before could then go. But they
  could go while somebody imports them.

How much a second export copies depends on how much compaction rewrote in between: see
[Sizing](#sizing).

### Object storage and sharing

[Exports](#exports) to a directory are the first step. Object storage takes the place of the
directory later.

To open an exported root without copying all of it, fetch the manifest and the upper levels. Other
tables are fetched when first read, verified against their name, and kept in a local cache. The
cache never affects what compaction produces, only how long it takes.

**Overflow.** The same mechanism lets a running store keep its deepest levels in object storage and
only a cache of them locally. Two problems need an early answer, because they could change the
compaction design:

- **Merging into remote tables.** A job may need tables that are not in the cache. They must be
  fetched before the record at which the job's output becomes visible, or that record waits. `plan`
  names every input at the start of a half, so they can be requested then.
- **Repeated work.** Every replica would download and merge the same tables. Because results are
  identical, replicas can share the outputs, and perhaps the work.

**Adopting a result.** A table's name is a hash that covers its content, so a replica that skipped the
work does not know the name. It needs two more things:

- **A job key:** a hash of everything that decides the output. That is the names of the input tables
  in order, the key range, whether the output is the bottom, the table and block size targets, the
  operators' identifier and the format version. Compression settings would have to be
  added.
- **A receipt,** stored under the job key, that lists the resulting tables.

A replica that finds no receipt in time does the work itself, so receipts change only how long a
cycle takes.

A receipt is a new thing to trust. The tables it names can be verified against their names, but not
that they are the right result. If every replica adopts the same wrong receipt, their root hashes
still agree, and the comparison that should reveal the fault shows nothing.

**The rule: adopt a result only when two other replicas posted the same one.** With one faulty
replica, nobody then adopts a wrong result, no sound replica stops, and nobody waits for one that
died. `engine/tests/adoption_tests.blood` checks this for one job and three replicas, and shows what
the rule needs:

- A receipt names the replica that posted it. Otherwise a faulty one could confirm itself after a
  restart.
- The job key has every setting that changes stored bytes.
- The tables are uploaded before the receipt is posted.
- A replica that is running late does the work, even if another one has started it.
- A replica whose own result differs stops only when two others agree against it.

Two replicas that make the same mistake defeat the rule. So does a bug that all of them have, but
doing all the work would not find that either.

**Sharing tables needs no receipts.** A replica that did the work knows the names, and need not
upload a table that is there already. So with three replicas:

| for each job | does the work, and downloads the inputs | uploads the result | a single wrong result |
|---|---|---|---|
| nothing is shared | 3 | 3 | shows in that replica's root |
| tables are shared by name | 3 | about 1 | shows in that replica's root |
| two must agree | 2 | about 1 | shows in that replica's root |
| take the first receipt, and check a share *p* of the jobs | 1 + 2*p* | about 1 | gets into every root unnoticed, unless its job is one of the checked |

- Checking half of the jobs costs as much as the rule, and misses half of the mistakes. Checking
  fewer misses more.
- With three replicas, receipts save only a third of the work and downloads, and with two, nothing.
- **So overflow starts without receipts,** and shares tables by name. We add receipts if a
  measurement shows that downloads cost too much.
- A table that is there already may be damaged. How the uploader checks it without a download is
  open.

*Measured* at 1/64 of the preset's sizes, with even keys and the deepest level counted as remote:
each byte received costs about 1.1 bytes downloaded and 1.1 uploaded, for each replica. The remote
level was only about twice the size of the one above. At the full growth factor of 8, expect several
times more. Sharing tables by name keeps replicas from multiplying the uploads. Only receipts would
reduce the downloads, and those of tables that are in the local cache cost nothing.

### Deleting shared tables

**This is open, and must be settled before [M6](#milestones) is built.** Nothing here is decided or
checked by a model.

Replicas share a table because they give the same content the same name. For the same reason, a name
can be needed again after its table was deleted:

- A replica that is behind, or replays its log, makes tables that the others have already dropped.
- A later cycle can produce the same content again.

A table that comes back is harmless to readers, since the same name means the same bytes. The danger
is the delete:

1. Replica A finds that the table is there, and skips the upload.
2. A cleaner, which decided earlier that nothing needs the table, deletes it.
3. A publishes a root that names a missing table.

Uploading every time does not help, because a delete that was sent before the upload can arrive after
it. Nor can we count on the storage to tell the two copies apart. S3 can delete [only if the ETag
matches](https://docs.aws.amazon.com/AmazonS3/latest/userguide/conditional-deletes.html), but the
same bytes can have the same ETag.

There are two directions, and they can be combined:

- **One replica at a time.** A replica holds a lease from before it looks for a table until its root
  is published, and cleaning needs the same lease. This suits exports, which one replica can write
  for all. It suits overflow less, because every replica's running store needs the shared tables, so
  the cleaner must know all their roots anyway. A lease also needs a clock. A delete that is still on
  its way when the lease expires can do harm, so a lease makes the gap small but does not close it.
- **Names that do not come back.** Put a cycle in a table's name, beside the hash: that of the first
  root to name the table. Replicas still agree on names, because cycles depend only on the log. A
  replica that is behind still makes old names, so this is not enough alone. The cleaner may delete
  a table only if no listed root names it, and every replica has published the root of the table's
  cycle or a later one. No replica then makes that name again, so a late delete does no harm.

The second looks better for overflow. An old reading of a replica's progress only delays a delete, and
no clock is needed. It has a price: the names in the manifest change, and with them the file format,
and equal tables from different cycles are stored twice. It also leaves questions:

- **Who lists the roots?** The list needs the published root of every replica, and each export, hold
  and snapshot that uses shared tables. A store does not know its replicas, so the caller must keep
  the list.
- **When does a replica join or leave?** One that starts from an old export makes old names again. So
  its root must be on the list before that export goes. A replica that was taken off the list must
  start again from a root that is on it.

Some rules hold in either direction:

- Upload the tables before the manifest that names them. When deleting, the manifest goes last, so
  that a cleaner that crashed can find the rest.
- If the list or any manifest on it cannot be read, delete nothing.
- Delete only files whose names have the form of ours.

A model comes before the code. It needs a replica that is behind, a delete that arrives late, a crash
at each step, and a replica that joins or leaves.

### Configuration and versions

Everything that changes stored bytes is in the manifest: format version, size limits, level limits,
and an identifier and version for the merge operator and the filter. A store refuses to open a
manifest whose operators it does not have. An old operator version stays in the code while any root,
export or replayable record uses it.

A configuration change is a log record. It takes effect at the end of its cycle, so every replica
switches at the same LSN. The caller sends it only once every replica runs code that supports the
new version.

Settings that do not change stored bytes are local: `LocalOptions` has how much snapshots may
keep and how much memory a private store's block cache may take. Replicas may differ in them.

### Shared memory: `Env`

Several stores in one process share memory through an explicit counted handle, `Env`, never a
process singleton. A host may put all stores in one `Env` or isolate workloads in separate `Env`s;
their configured budgets sum. `Env` budgets bound the accounted engine pools described below; they
are not a hard process RSS ceiling, because Section 8 of
[STATIC_MEMORY.md](STATIC_MEMORY.md#8-uncounted-items-and-known-limits) lists memory outside them.
`Store.create_in`, `Store.open_in` and `Store.import_in` put a store in an `Env`. Without one,
`Store.create` and `Store.open` make a private `Env` sized for that store
(`EnvConfig.for_store`).

[STATIC_MEMORY.md](STATIC_MEMORY.md) is the full reference. In brief, `EnvConfig` sets:

- **`memtable_bytes_max`:** total slabs all stores may reserve for active and flushing memtables.
  Slabs are fixed at 1 MiB. Under `Config.default()`, each store reserves 67 MiB
  (`memtable_slabs_reserved` in [`engine/slabs.blood`](../engine/slabs.blood)): 50 for a full
  previous memtable, and 17 for `1/16` of a cycle. Each part also has room for one record of maximum
  size with as many entries as fit. A store that cannot reserve them is refused at open with
  `MemoryFull`; `apply` never waits for slabs.
- **`shared_memtables`:** off by default. If set, stores reserve no slabs and share
  `memtable_bytes_max` as they need it, so many more fit. A record then goes in only if the store
  can get every slab that it may need. Otherwise `apply` returns retryable `MemoryFull`, and
  no LSN or root changes ([Memtables that stores share](STATIC_MEMORY.md#23-memtables-that-stores-share)).
- **`snapshot_slab_bytes_max`:** shared slab budget for memtables that only snapshots need. When all
  stores exceed it, the oldest such memtables across stores expire (`SnapshotTooOld`). A store
  without records cannot let go until its next record or close.
- **`cache_bytes_max`:** one shared S3-FIFO block cache, split into at most 64 shards with
  variable-size blocks. It is keyed by BLAKE3, so sharing never changes a read or a root. Table
  metadata beyond its own budget borrows from it.
- **`scans_max` and `snapshots_max`:** shared reader slots: 32 scans and 1,024 snapshots with
  `EnvConfig.for_store`. Each store also has one reserved scan slot and one reserved snapshot slot
  for its writer, so one store holds at most `snapshots_max + scans_max + 2` pins. When a shared
  pool is exhausted, reads fail with retryable `TooBusy`; `apply` is unaffected.
- **`oversize_bytes_max`:** shared FIFO budget for flush and compaction steps on blocks and entries
  larger than 1 MiB. The one-store default is `7 * (record_bytes_max + block_bytes_target)`, about
  28.1 MiB. A store waits its turn with no store lock; a trap ends its turn through
  `Env.release_oversize`.
- **`metadata_bytes_max`:** one budget for table indexes, filters, footers, first and last keys,
  and table lists of all stores. Beyond it, tables take from the cache; beyond both, each store
  expires its own oldest snapshots that keep replaced tables (per store, not globally ordered), and
  then `apply` returns retryable `MemoryFull`. That `MemoryFull` is global to the `Env`: tables kept
  by any store can make any store's `apply` fail. It clears once enough tables are freed—when the
  owning store runs cleanup (`apply`, or `publish` when a root waits), closes, or is reclaimed—or
  when the operator raises `metadata_bytes_max` or `cache_bytes_max` sufficiently. Releasing a
  snapshot alone does not free its table metadata immediately. It never stops a store. A new store
  is refused with
  `MemoryFull` if it does not fit or other stores hold four fifths of the budget.

`Env.resize_cache` and `Env.resize_metadata` change their budgets at runtime. The snapshot slab
budget, `scans_max`, `snapshots_max` and `oversize_bytes_max` are fixed when the `Env` is created.
`Env.reclaim(store_id)` returns a trapped store's share of `Env`; `Env.release_oversize` ends its
large step first. `prefault` is off by default.

## Interface

The caller's operators are a service, `Operators`, that every call which may need them takes from
its surroundings. This is the engine, `xf.Store`. A caller that wants files uses `xf.disk.Store`,
whose `create` and `open` also take a path and the range of LSNs that the caller's log has held, and
which adds `publish`, `lsn_durable`, `close` and what is needed for [exports](#exports).

```blood
pub fn Store.create(config: Config, options: LocalOptions) -> Store
pub fn Store.open(move manifest: Manifest, options: LocalOptions) -> Store

pub fn Store.apply(mut s: Store, lsn: Lsn, batch: Batch) fails { ApplyError }
pub fn Store.lend(mut s: Store, is_wanted: bool) -> Option<Loan>
pub fn Store.is_waiting(s: Store, batch: Batch) -> bool
pub fn Loan.advance(mut l: Loan, bytes: u64)
pub fn Store.take_back(mut s: Store, move l: Loan)
pub fn Store.give_up(mut s: Store, move l: Loan)
pub fn Store.root_defined(s: Store) -> Root
pub fn Store.root_published(s: Store) -> Root
pub fn Store.unpublished(s: Store) -> Option<Manifest>
pub fn Store.mark_published(mut s: Store, root: Root)
pub fn Store.hold_published(s: Store) -> Option<RootHold>

pub fn Store.get(s: Store, key: Vec<u8>) -> Option<Vec<u8>>
pub fn Store.snapshot(s: Store) -> Snapshot fails { TooBusy }
pub fn Store.reader(s: Store) -> Reader
pub fn Reader.snapshot(r: Reader) -> Snapshot fails { StoreClosed, TooBusy }
pub fn Reader.share(r: Reader) -> Reader
pub fn Reader.get(r: Reader, key: [u8]) -> Option<Vec<u8>>
    fails { StoreClosed, TooBusy, SnapshotTooOld }
pub fn Reader.get_in_memory(r: Reader, key: [u8]) -> Option<Vec<u8>>
    fails { StoreClosed, TooBusy, SnapshotTooOld }
pub fn Reader.release(move r: Reader)
pub fn Snapshot.share(s: Snapshot) -> Snapshot fails { SnapshotTooOld, TooBusy }
pub fn Snapshot.get(s: Snapshot, key: [u8]) -> Option<Vec<u8>>
    fails { SnapshotTooOld }
pub fn Snapshot.scan(s: Snapshot, from: Vec<u8>, to: Vec<u8>) -> Scan
    fails { SnapshotTooOld, TooBusy }
pub fn Snapshot.scan_back(s: Snapshot, from: Vec<u8>, to: Vec<u8>) -> Scan
    fails { SnapshotTooOld, TooBusy }
pub fn Scan.next(mut s: Scan, bytes_max: u64) -> Vec<(Vec<u8>, Vec<u8>)>
    fails { SnapshotTooOld }
pub fn Scan.visit(mut s: Scan, bytes_max: u64, f: |[u8], [u8]| -> ()) -> u64
    fails { SnapshotTooOld }
pub fn Scan.expect(mut s: Scan) fails { SnapshotTooOld }
pub fn Scan.close(move s: Scan)
pub fn Snapshot.release(move s: Snapshot)
pub fn Store.close(move s: Store)
```

In `xf.disk`:

```blood
pub fn Snapshot.get_in_memory(s: Snapshot, key: [u8]) -> Option<Vec<u8>>
    fails { SnapshotTooOld, WouldBlock }
pub fn Scan.visit_in_memory(mut s: Scan, bytes_max: u64, f: |[u8], [u8]| -> ()) -> u64
    fails { SnapshotTooOld, WouldBlock }

pub fn Store.export(s: Store) -> Export fails { ExportUnderway }
pub fn Export.root(e: Export) -> Root
pub fn Export.copy_to(e: Export, to: str) -> ExportCount fails { ExportRefused }
pub fn Export.release(move e: Export)

pub fn exports_in(path: str) -> Vec<Root>
pub fn Store.import(from: str, root: Root, path: str, log: LogRange, options: LocalOptions) -> Store
    fails { StoreRefused }
```

Every call that compacts or reads also `needs { TableFiles, Operators }`, and can fail with
`IoError` or `Corrupt`. A read that failed can be tried again. After a failure in `apply` the store
takes no more records, and `xf.disk` turns it into `Stopped`.

- **`Batch` holds `put`, `delete` and `merge` writes, and a checkpoint flag.**
- **There is no local `checkpoint()` or `flush()` call.** It could end a cycle on one replica only.
  [A seal](#records-that-do-not-wait) is a way to apply a checkpoint record, not such a call.
- **When work happens never changes the result.** The tests do any part of the work early to check
  this, with `compact_ahead` in `engine/tests/workload_tests.blood`. No caller can stop work in the
  middle: a loan comes back only when it is done.
- **`apply` can fail in different ways, and callers must not confuse them.**
  - `RecordTooLarge`: the record itself is invalid. Every replica rejects it the same way, and the
    store is unchanged. The caller must then apply an empty batch at the same LSN. Skipping it
    silently would give replicas different record counts, and so different roots.
  - `OutOfOrder`: the LSN is at or below the applied one. The store is unchanged, and the caller has
    lost its place. Replay starts exactly after `lsn_durable`.
  - `RootWaiting`: the last root is not published yet, and either the record ends a cycle or the
    tables that this root replaced have to go first. The record is not applied. `xf.disk` publishes
    the root and applies the record again, so its callers never see this. The store keeps the
    slabs for the record until then.
  - `MemoryFull`: the tables of all stores in the `Env` need more memory than they may take. The
    condition is global to the `Env`, not local to the store. The record is not applied: the applied
    LSN, the keys and the values stay as they were, and the store goes on. But the store has tried
    to make room first. So the shared cache can be smaller, snapshots can have expired
    (`SnapshotTooOld`), and `xf.disk` can have published a root that was waiting, which moves
    `lsn_durable` forward. None of this changes a root. Only this machine is short of memory, so the
    caller must never skip the record. It clears once enough tables are freed—when the owning store
    runs cleanup (`apply`, or `publish` when a root waits), closes, or is reclaimed—or when the
    operator raises `metadata_bytes_max` or `cache_bytes_max` sufficiently. Releasing a snapshot
    alone does not free its table metadata immediately. Then the caller applies the same record
    again. With `EnvConfig.shared_memtables`, `MemoryFull` can also mean that the memtables of all
    stores take too much. Then no LSN or root has changed, and it clears once other stores give slabs
    back. Snapshots have expired only if tables took too much as well.
  - `Stopped`, from `xf.disk` only: this machine failed, for example because its disk is full, a
    sync failed or a table is damaged. The record is still valid. The caller must reopen the store
    and replay, and never skip the record.

**Not built yet:** changing the configuration or the operator version through a log record, and the
set of operator versions that replay across a change needs. Until then a store keeps the
configuration and operators it was created with.

### Concurrent readers

One thread applies records. Any number of others read, each through its own `Snapshot`.

- **The store and its readers share one small state behind a lock** (`engine/read_state.blood`):
  memtables, table indexes, the sets of tables that were visible, and which snapshots still need
  which. Nobody reads a file while holding the lock. A reader takes it to look up one key or to copy
  one batch of the memtable, then reads blocks and runs the operators without it. That bounds how
  long a reader can hold up `apply` by the versions it copies, and never by the host's code.
- **Readers on different seats do not wait for each other while nothing changes.** The lock
  (`engine/read_mostly.blood`) has two forms.
  - *One mutex*, while the store changes often. A write takes it and nothing else, so a store that
    only writes pays nothing for its readers.
  - *Eight seats*, after 64 reads in a row without a change. Each seat has a share of the state and
    a mutex on cache lines of its own, and a read takes only the mutex of its reader's seat. Two
    readers on the same seat still wait for each other. The next change takes the shares back
    first, one seat at a time: nine mutexes instead of one, once. So it waits for the reads that
    are going on, as it does with one mutex.
  - Each new handle on the state gets the next seat in turn: the store itself, `Store.reader`,
    `Reader.share`, `Snapshot.share`, a loan to a helper and a hold on a root. So eight readers
    made in a row, with no other handle between them, are on eight seats. A ninth shares one, and
    one of the eight shares that of the store.
  - A new snapshot inherits the seat of the `Reader` or `Store` that it came from, and a scan that
    of its snapshot. So threads that each take a snapshot from one reader wait for each other.
    `Snapshot.share` pins the same state again, but its handle gets the next seat in turn.
  - Pinning and unpinning a snapshot are reads too. The pins have a small mutex of their own inside
    the state. Otherwise each read of a block from disk would take the shares back twice.
  - The order is the owner's mutex, then one seat, then the pins. Whoever has the pins takes no
    other, and a reader lets go of its seat before it waits for the owner. No lock of `Env` is ever
    held together with one of these.
  - Two things still take turns. Reads of the same cached block wait for the lock of its shard of
    the block cache. So do calls on one handle. `Reader::get` picks a handle from a lock-free
    64-slot pool, and each clone goes back to the one that it used last. `snapshot()`, and the
    fallback when all 64 slots are busy, serialize on the base handle's mutex. So a clone for
    each thread is as good as a reader of its own from `Store::reader`.
- **A reader never sees half a step.** It reads the memtable and the set of tables that its snapshot
  was pinned to. A whole record becomes visible while the lock is held once, and so does each new
  set of tables, which reads the same as the one before.
- **Any thread can take a snapshot,** with a `Reader` that the store gave it. It gets the state after
  the last applied record.
- **A `Reader` gets one key without a snapshot, if the answer is in memory.** It copies what the
  memtables have under one lock, and that is the state it answers from. Then it needs only blocks
  from the cache. A block is named by the hash of its bytes, so a cached one is right even if its
  table is gone by then, and nothing has to be pinned.
  - If a block is not in memory, or the key's complete entry versions in a memtable exceed one
    slice (more than 4,096 versions or 256 KiB across multiple versions, counting the base value
    and operands together; a single larger entry still fits in one slice), `get` takes a snapshot
    and looks the key up again. So the bound on pins stays as it is.
  - Only then can it fail with `TooBusy`, or with `SnapshotTooOld` if the store expired that
    snapshot before the call was done. For a multi-slice key, this can happen even when all
    versions are in memory. If the store was closed meanwhile, it says `StoreClosed` instead.
  - `get_in_memory` says at once that a block is missing: `WouldBlock`, also when no slot is free.
  - *Replicas and recovery.* These answers depend on one machine's cache and load, so 24 equal
    replicas may give different ones. They never change a root. After `TooBusy` the caller releases
    snapshots and calls again. After `SnapshotTooOld` it calls again, and reads a newer state. After
    `WouldBlock` it calls `get` where it may wait. `StoreClosed` stays until the store is opened
    again, with a new `Reader`.
- **`Snapshot` and `Scan` are linear,** so the compiler rejects one that is never given back. A scan
  holds its own share of the snapshot, so the snapshot it came from can be released first. To read
  from another thread, send it a share through a channel.
- **The store decides how long a snapshot lives.** `LocalOptions` says how much all of them together
  may keep that nothing else needs, on disk and in memory. When a cycle ends with more, the store
  expires the oldest ones, frees what only they needed, and only then may their files be deleted. So
  a long query lasts as long as there is room, and a reader that forgets its snapshot cannot take
  more than that room. Closing the store expires all of them.
- **One snapshot costs little.** It keeps the memtable of its cycle, and of the tables only those
  that compaction has replaced since. If the memtable before that was not in tables yet, the
  snapshot moves on to those tables once they are visible. Only a read that began before then keeps
  that memtable: a scan until it is closed, and a `get` until it returns, if the key has so many
  operands that it takes more than one lock. So on disk a snapshot can never keep more than the
  store's size when it was taken, with the writes of the last cycle in tables. The preset allows
  32 GiB on disk and 256 MiB in memory, so a store of up to 32 GiB never expires its only snapshot
  for disk space.
- **After any failed read, a snapshot checks its age again.** Blocks are read by table name. A
  snapshot does not hold its files open, because it can need thousands of them. So a read can
  find the file gone, or half written if the same table is being built again. If the snapshot has
  expired by then, the error is `SnapshotTooOld`. Only one that is still served can report a damaged
  or missing table.
- **A scan returns batches,** so the caller chooses how much memory they take. A batch holds at
  least one pair, even if that pair alone is larger than `bytes_max`. An empty batch means that the
  scan is over. Besides the batch, a scan holds one block for each level. `visit` lends the same
  pairs to a function instead, so a pair that needs no merge is not copied at all.
- **`scan_back` goes from the last key to the first.** So its first pair is the last one in the
  range, and there is no other call for that.
- **`Scan.expect` asks the disk for the first blocks and returns at once.** A caller that needs
  several scans can call it on each before it reads the first, so that the disk works on all of them
  together.
- **`get_in_memory` and `visit_in_memory` never use the disk.** They answer from the memtable and
  the cache, or fail with `WouldBlock`. The caller can then make the same read on a thread that may
  wait. A scan goes on from where it was, with either call. They can still wait for the lock, which
  nobody holds while using the disk. A scan reads no block that is wholly outside its range, so the
  end of the range does not cause a `WouldBlock` either.
- **A failed read and a damaged table are different errors,** as [FAULTS.md](FAULTS.md) promises.
  `IoError` means that the disk did not answer; the same call can be tried again, and a scan skips
  nothing. `Corrupt` means that it answered with the wrong bytes, or that the file is missing.

*Considered instead for the tables:* a counted reference to each table in every snapshot, so that
readers need no lock to find a block. But a snapshot of a large store would count thousands of them,
and the store would still have to ask which tables are in use before it deletes a file. Only what is
read now is counted: compaction takes one reference for each table that it reads, and a scan one for
each level during a call. So neither takes the lock again for each block of a table.

*Considered instead for how long a snapshot lives:* a number of cycles. It is simple, but says
nothing about cost: the same number is a few seconds in a busy store and hours in a quiet one. With
64 cycles, a query had to end before about 2 GiB of writes, however much room there was.

*Considered instead for the lock:*

- *One mutex for everything.* It was so at first. Eight threads that got keys from memory did fewer
  gets per second together than one thread alone.
- *Seats only.* Each write would take eight mutexes instead of one, also in a store without readers.
- *A copy of the state for each change, which readers share.* A record would copy the lists of
  tables and pins, and the memtable changes in place, so it would need a lock anyway.

*Considered instead for the memtable:*

- *A tree that copies the changed path on each write.* Readers need no lock at all, but every write
  allocates. This is the next step if the lock shows up in measurements, and callers would not
  notice the change.
- *Copying the memtable into each snapshot.* Simple, but it copies up to 36 MiB on the thread that
  applies.
- *A concurrent skip list, as RocksDB has.* Fast, but it needs unsafe code, which the engine does
  without so far.

**The memtable is a B+ tree in slabs of 1 MiB.** `engine/memtable.blood` describes it. Entries are
copied into slabs once and never move, and the tree sorts their positions. So it allocates nothing
for a write, takes 20 bytes and at most about 10 for the tree beyond each key and body, and is freed
by giving its slabs back.

- A store keeps free slabs for its next memtable, but no more than the larger one of the last two
  had, so that an early checkpoint does not empty the pool. It gives the others back to the system,
  one for each record.
- A large value goes on in the next slab, and so does a key of more than 4 KiB. So no slab has to be
  as large as the largest record.
- Positions have 32 bits, so `memtable_bytes_max` can be 512 MiB at most. With one record of tiny
  entries on top, that takes less than 1.7 GiB.
- Each entry says how many bytes all versions of its key have up to there. Nearly every record may
  write the same key, and a flush has to know the size of all that to keep its pace. Reading 34,000
  versions one by one, far apart in memory, once took it 3 ms.
- A flush copies the versions of one key in slices too, and carries what they come to so far from
  one slice to the next. So a key that thousands of records merged into neither fills the memory nor
  makes readers wait.
- A record goes in under the lock in parts of about 256 KiB, so that a large one does not hold up
  readers. They see none of it before the last part.

*Considered instead for the memtable's own structure:*

- *Blood's `BTreeMap`, with a list of versions for each key.* This was the first one. It allocated
  two or three times for each write, and took 746 MiB for 32 MiB of 4-byte keys without values.
  Freeing that took a second, so later records had to do it bit by bit. It can only be read forwards,
  so going backwards needed a second, sorted list of some keys.
- *One block of memory that is large enough for any memtable.* A little simpler, but a store that is
  quiet would hold all of it, and stores could not share what they do not use.
- *Slabs of 4 MiB.* The largest entry does not fit in one either, and quiet stores would hold more.

*Considered instead for reads that must not wait:* an argument through every read of the engine. But
the engine reaches files only through `TableFiles`, so `xf.disk` gives such a read a `TableFiles`
that has none.

*Considered instead for the whole:* one thread that takes turns between records and reads. It needs
no sharing, but a slow read from disk would delay `apply`, and reads could not use more than one
core.

### Transactions

A caller may need to read writes that it has not applied yet. Restate does: one of its transactions
spans up to 32 log records, and later ones read what earlier ones wrote. RocksDB has
`WriteBatchWithIndex` for this. Here it is `Transaction`, in the Rust binding
(`rust/src/transaction.rs`). The engine knows nothing of it and only ever gets finished
records.

```rust
fn Store::begin(&mut self) -> Result<Transaction, Error>
fn Transaction::put(&mut self, key, value)               // and delete, merge
fn Transaction::get(&self, key) -> Result<Option<Cow<[u8]>>, Error>
fn Transaction::get_ref(&mut self, key) -> Result<Option<&[u8]>, Error>
fn Transaction::scan(&self, from, to) -> Result<TransactionScan, Error>
fn Transaction::save_point(&self) -> SavePoint
fn Transaction::roll_back_to(&mut self, SavePoint)
fn Transaction::end_record(&mut self, lsn, is_checkpoint) -> Result<(), Error>
fn Transaction::commit(self, &mut Store) -> Result<(), Error>
```

- **A transaction is a snapshot and the writes on top.** Reads merge the two, with the operators of
  the store. It owns its snapshot, so a caller cannot read its writes over the wrong state. The
  snapshot can expire like any other.
- **`get_ref` lends what the store lent,** as a snapshot does. `get` copies it once, because threads
  that share the transaction may read at the same time.
- **Each write belongs to a record,** and `commit` applies the records one at a time. Replicas may put
  different records into one transaction, so applying it as a whole would give them different roots.
- **A record that is too large is refused when it ends,** not when it is applied. By then, later
  records could have read its writes on one replica, and not on another that put them into a
  transaction of their own.
- **`commit` refuses with `Outdated`** if the store has applied other records since the transaction
  began, because it did not read them.
- **Writes are kept once, in the order they came,** already encoded for the engine. A sorted map has
  the newest write to each key, and each write names the one before it to the same key. So rolling
  back takes writes off the end and costs no more than making them did.
- **Merging waits for a read.** Restate merges into its statistics with every record but does not read
  them in a transaction. A read goes back through all operands since the last value, so reading a key
  after each of many merges is slow.

*Measured* with [`compare/`](../compare/README.md), files in memory, median of three runs, means in
microseconds. "Eager" is what this replaced: a map of what the writes add up to, which merges at
once.

| | `Transaction` | eager | RocksDB |
|---|---|---|---|
| buffer the writes of a record, 2 records in a transaction | 0.6 | 0.7 | 1.8 |
| the same, 128 records | 1.1 | 1.2 | 2.7 |
| begin, 128 records in the transaction before | 0.5 | 12.1 | 0.4 |
| calls of merge operators in the run, 128 records, thousands | 284 | 499 | 265 |

Reads take as long as with the eager map. What still separates them from RocksDB is in the engine.

*Considered instead:*

- *Merging at once.* Reads after merges are faster, but each merge calls an operator, and rolling back
  has to restore what was merged.
- *A buffer without a snapshot, which takes one for each read.* It could be used again after a commit,
  but nothing would stop a caller from passing the wrong snapshot. The store keeps the memory of the
  last buffer instead.
- *In the engine.* It would then need a way to undo.

What Restate's transactions use at `c9ec13e60` is all here: point reads, scans forward, one save
point at a time. Its backward scans, the last key of a range, and reads that must not wait for the
disk all happen outside transactions, on the store or a snapshot.

### From Rust

The crate [`xf`](../rust/README.md) is a Rust program's way to a store: `Store`, `Snapshot`, `Scan`,
`Transaction`, `Export` and the trait `Operators`. Under it is a C interface (`embed/`). A call
through it should cost what the same call costs inside Blood, so:

- **Snapshots and scans lend.** `Snapshot::get` returns `&[u8]` in memory that Blood owns. `Scan`
  gets many pairs in one call and goes through them without another. The borrow ends at the next
  call on the same snapshot or scan, and Rust's compiler enforces that. Neither copies nor allocates
  in Rust. Blood still does its own work first: it unpacks blocks, merges operands, and copies the
  result into the buffer that it lends. `Reader::get` copies the value once more, into a `Vec` of
  the caller.
- **Operators write into the store's memory.** They get an `Output` with as much room as a result may
  take. The store fills it with zeros first, so an operator never sees other bytes.
- **Writes are encoded once.** That copies them into a buffer that the store keeps. Blood reads them
  there, and copies them into its memtable.
- **Failures stay on their side.** A panic never crosses into Blood, and a trap never into Rust: each
  becomes `Error::Stopped`.

*Measured* with `trial/cost.sh`, which makes the same calls from Blood and from Rust: instructions,
and nanoseconds as the best of seven runs on the devbox, with everything in memory. "Before" is the
binding that copied each result into a buffer of the caller. The numbers in Blood are today's, too.

| call | in Blood | from Rust before | from Rust | ns in Blood | before | now |
|---|---|---|---|---|---|---|
| get, from a table | 9,143 | 15,824 | 9,547 | 655 | 976 | 674 |
| get, from the memtable | 3,689 | 10,269 | 4,186 | 362 | 649 | 387 |
| get that merges 64 operands | 54,554 | 95,218 | 75,345 | 1,870 | 3,634 | 2,814 |
| scan of 20,000 pairs, for each | 1,314 | 3,399 | 1,584 | 62 | 147 | 70 |
| apply a record with 4 puts | 28,588 | 37,368 | 35,261 | 1,617 | 2,240 | 1,771 |

What is left:

- **Entering the store takes about 500 instructions,** or 20 to 45 ns: it checks the number that
  stands for the snapshot, and prepares to catch a trap with `setjmp`.
- **A scanned pair is copied once,** into the batch. Lending it from its block would save about 10 ns,
  but the scan would have to keep every block of a batch.
- **A call to an operator adds about 330 instructions,** or 15 ns, for the zeros and for catching a
  panic.
- **`apply` moves the store out of its slot and back,** which is about 2 KiB each way.

*Considered instead:* letting the compilers inline across the two languages. A function that calls
`setjmp` cannot be inlined, and every call into Blood needs one, or a trap would end the process.

*Considered instead:* leaving out the zeros, or the check of the number. Each saves a few
nanoseconds. But an operator could then read memory that nobody wrote, and a mistake in the crate
could damage a store instead of being refused.

### Merge operators and filters

```blood
pub shareable service Operators {
    fn id() -> u64
    fn apply(key: [u8], value: Option<[u8]>, operand: [u8]) -> Vec<u8>
    fn combine(key: [u8], older: [u8], newer: [u8]) -> Vec<u8>
    fn keep(key: [u8], value: [u8]) -> bool
}
```

The store decides when to call these, so each has a law to obey:

- **Operands may be combined before they are applied:** `apply(apply(v, a), b) == apply(v,
  combine(a, b))`.
- **`combine` is associative:** `combine(combine(a, b), c) == combine(a, combine(b, c))`.
- **A dropped value must act as absent:** if `keep` rejects `v`, then `apply(v, a)` must equal
  `apply(none, a)`.
- **Results do not outgrow their inputs:** a result is no longer than the value and operand it was
  made from together. Work bounds count input bytes, so an operator that turned small operands into
  large values could fill a level faster than the budget empties it. An operator that needs room,
  such as a counter, uses fixed-size operands or the shortest encoding.
- **Always return, within the size limit.** Operators have no `fails`. All replicas run the same
  operator on the same bytes, so one that traps stops all of them, and replay stops them again.
- **Results depend on the arguments alone.** Nothing checks this but a comparison of roots.

**Why a service.** A Blood trait would let the compiler prove that operators are pure, and a store
could own them. But Blood 0.0.19 refused each way we tried to call Rust from a trait: a layer inside
the method, an exported function, and `needs` on the method. So operators written in Rust need a
service. This has two costs. Purity becomes a law like the others, for operators written in Blood
too. And a caller could pass other operators than the store was opened with: `apply`
traps if the identifier differs, but reads do not check it.

The store traps on a result that breaks either size rule. `operators_obey` checks the laws, except
for the record size limit, for given inputs. Test every operator with it, on generated
inputs, before use.

### A watermark for the filter

Status: **undecided, and not built.** It is written down in case a caller has a real use for it, and
no milestone includes it until then. The use would be expiry: a filter must not read a clock, so the
log would say how far time has come. [SURVEY.md](SURVEY.md#garbage-that-depends-on-time) has systems
that do something like this. Today a caller deletes what has expired, through the log.

```blood
fn keep(key: [u8], value: [u8], watermark: u64) -> bool
```

- **It is one `u64` for each store,** and starts at zero. `xf` gives it no meaning: it may be a
  time, a revision or an LSN.
- **Only a log record raises it,** together with its writes. A record with a lower value leaves it
  as it is, so a new leader whose clock is behind does no harm.
- **Only `keep` gets it.** `apply` and `combine` do not, because when they run depends on
  compaction.
- **A snapshot keeps the watermark of its LSN** for as long as it lives.
- **A root's manifest has the watermark of the root's LSN.** So it survives restarts, exports and
  imports, and it needs a new format version.
- **All compaction of a cycle uses the watermark of the root that the cycle started from.** It is
  known before any of that work begins, also on a helper that works ahead.

Two laws join those above:

- **What is dropped stays dropped:** if `keep(k, v, c1)` is false, then so is `keep(k, v, c2)` for
  every `c2 >= c1`.
- **A value that can be dropped at any watermark acts as absent in a merge, even before that:** if
  `keep(k, v, c)` is false for some `c`, then `apply(v, a)` equals `apply(none, a)` for every `a`.

**An older snapshot** is safe while compaction uses a newer watermark, but not because of the first
law. The snapshot pins the tables from before, and never reads the output. Later snapshots do read
it. Theirs is at least the watermark that compaction used, so by the first law they would have
hidden whatever it dropped. This is why compaction must not use a watermark newer than its root's: a
snapshot could then see the output and still be behind it.

**A merge on top of a value that expires** is what the first law does not cover. Take a counter of 5
that expires at 100, and an operand that adds 1 and moves the expiry to 200. At watermark 150:

| compaction | a read returns |
|---|---|
| merged the two before the counter expired | 6 |
| dropped the counter first, with the operand still in a level above | 1 |

Replicas with one configuration would still agree, because they compact at the same records. But the
result would depend on compaction, which breaks [guarantee 2](#guarantees). The second law rules
this out. In practice, **keys whose values expire take `put` and `delete`, and no merges** that
build on the old value. A caller that needs an expiring counter reads it and writes the new value.

**A transaction has to follow the watermark of its own records.** It may span several, and one of
them may raise it. Reads after that record use the new one, although the snapshot below has the old
one. Otherwise a replica that put the same records into two transactions would read something else,
and could write something else. Rolling back to a save point takes back a raise as well.

**What this does not do:**

- *Free space by itself.* Raising the watermark hides values at once. They leave the disk when
  compaction next rewrites their table at the bottom, which may be never: see [question
  5](#open-questions).
- *Collect old versions.* One may go only if a newer one exists, and `keep` sees one entry at a
  time.

*Considered instead:* passing the watermark to `apply` too, so that it could treat an expired value
as absent. That does not help: a merge before the expiry and one after it would still differ.

*Checked* with a throwaway model of one key, 20,000 random logs for each case, against reads of the
whole log. With `put` and `delete` only, no read differed, in old snapshots or new ones. Compaction
ahead of its root's watermark gave wrong reads, and so did merges like the one above. If this is
built, it needs the same as tests of the engine, and `operators_obey` has to check both laws.

## Sizing

Figures are estimates unless marked as measured.

Preset `Config.default()`:

| parameter | value | why |
|---|---|---|
| `memtable_bytes_max` | 32 MiB | One flush. At 50 MB/s of writes, a cycle lasts about 0.7 s, or less if entries are small. At most 512 MiB. |
| `cycle_records_max` | 65,536 | Bounds replay when records are tiny. |
| `table_bytes_target` | 8 MiB | Small enough to fetch on demand. |
| `block_bytes_target` | 16 KiB | One read per level. |
| level 1 limit | 64 MiB | Two memtables. See below. |
| growth factor | 8 | As in TigerBeetle. |
| `first_cycle_from` | 0 | The first cycle is whole. For stores that share a disk, see [Stores that take turns](#stores-that-take-turns). |
| levels | 5 | About 293 GiB in total: 64 and 512 MiB, 4, 32 and 256 GiB. |

- **Disk writes.** The target is to match RocksDB with Restate's settings, which work well enough in
  practice.
  - *Estimate:* with keys spread evenly over a full tree, up to about 40 bytes written per byte
    received: 1 for the flush, 3 for level 1 and 9 for each of four deeper levels.
  - *Measured* at 1/64 of this preset's sizes, but with level 1 twice as large, against RocksDB with
    matching level sizes and no compression. The workload is 600,000 puts of 16-byte keys and
    100-byte values. Skewed means that 90% of writes go to 5% of keys. Only three levels were in
    use, so this says little about very large stores.

    | bytes written per byte received | even keys | skewed keys |
    |---|---|---|
    | RocksDB, with Restate's memtable settings | 6.1 | 2.5 |
    | `xf` | 9.9 | 5.5 |
    | `xf`, memtable twice as large | 7.4 | 3.5 |

  - Restate gives RocksDB at least three memtables, merges two of them into each flush, and merges
    two flushes at a time into level 1. So RocksDB rewrites level 1 less often, and drops
    overwritten keys before they reach disk. A larger memtable narrows the gap but does not close
    it.
  - **Decision:** level 1 holds 64 MiB. It had 128 MiB until the recorded workload in
    [`compare/`](../compare/README.md) showed that less is better. A cycle rewrites most of level 1,
    however little the flush brings. With 128 MiB, that was 2.8 of the 4.5 bytes written for each
    byte received. *Measured* on one store with 200,000 requests retained, a helper and 1,000,000
    records, on a shared machine:

    | level 1 limit | written for each byte received | CPU seconds | files at the end |
    |---|---|---|---|
    | 256 MiB | 6.61 | 38.4 | 1,093 MiB |
    | 128 MiB | 4.53 | 30.7 | 1,082 MiB |
    | 64 MiB | 3.68 | 28.9 | 1,049 MiB |
    | 32 MiB | 3.59 | 27.9 | 1,029 MiB |

    With 3,000,000 records, 64 MiB still wrote less than 128 MiB: 3.72 against 4.58. 32 MiB gains
    little more, and is the least that `Config.validate` accepts with this memtable.
  - *Considered instead:* six levels, which plan for 2.3 TiB. But the cycle's budget has a part for
    each level, whether or not it holds anything: 4,860 MiB instead of 3,908 MiB, for every store.
    A store with five levels that outgrows them gets a larger growth factor, and its budget stays
    below that of six until the deepest level holds more than 915 GiB.
  - The other values of the preset stay until such a run shows that others are better.
- **Reads.** A lookup reads at most one block from the flush table and one per level. The
  filters avoid most of these for keys that a table does not have.
- **Memory.** Each store reserves 67 MiB of 1 MiB slabs for its active and flushing memtables
  under `Config.default()`. [STATIC_MEMORY.md](STATIC_MEMORY.md#21-slabs-and-per-store-reservations)
  derives that number. Its slabs go to the active memtable, and to the last one until that is in
  tables. So typical use is little more than one memtable: *calculated*, about 36 MiB for entries of
  130 bytes. `Env`
  shares one block cache (64 MiB preset for one store), one snapshot slab budget (256 MiB), the
  `oversize_bytes_max` and `metadata_bytes_max` budgets, and the reader
  `scans_max`/`snapshots_max` slots. Per-store `WorkBuffers` grow at first use and keep about
  5.0 MiB after an ordinary default flush. Table indexes, filters and snapshots add to this.
  *Calculated* from the code, for 100 GiB of entries in 16 KiB blocks: 0.8 GiB of indexes, and
  filters of 1.6 bytes for each key. Opening reads all of that. Thousands of large stores in one
  process would need indexes that are loaded when used; [STATIC_MEMORY.md](STATIC_MEMORY.md) has
  the budgets and the uncounted limits.
- **Size.** The deepest level has no limit. A store past its planned size writes more for each byte
  it receives, and more slowly than it grows: at ten times the preset's size, the growth factor is
  15 instead of 8, and a cycle's budget is 1.5 times as large.
  *Considered instead:* dividing a wide table into jobs that fit a fixed budget. No job would then
  be too large, but a level would still receive more than such a budget can move on. Before either,
  the deepest level could become so large that nothing moved into it. The levels above filled up,
  and the store stopped for good, on every replica at the same record.
- **Replay.** At most the current cycle and one unpublished root: 64 MiB of writes.
- **Manifest.** About 200 bytes per table. A 100 GiB store has about 12,800 tables and a 2.6 MB
  manifest, or about 0.08 bytes per byte received in a full cycle. A cycle that ends early still
  writes the whole manifest. Above that size the manifest should be split; see [Open
  questions](#open-questions).

- **Exports.** Each copies what compaction rewrote since the one before.
  - *Measured* with `trial/export.sh` on a gp3 volume of EBS that other programs were using. Another
    thread exported the root while the store took records. Figures are for the last quarter of each
    run. The second workload is that of [`compare/`](../compare/README.md): 5.6 million records,
    about 5 GiB of writes.

    | | even keys | what Restate does |
    |---|---|---|
    | the store at the end | 3.1 GiB | 1.7 GiB |
    | writes between two exports | 32 to 40 MiB | 64 MiB |
    | bytes that each export copied, in the middle | 392 MiB | 262 MiB |
    | the same as a share of the root | 7 to 19%, 14% on average | 14 to 19%, 17% on average |
    | time for an export, in the middle | 5.2 s | 3.3 and 4.2 s, in two runs |
    | time to import the root halfway | 1.8 GiB in 52 s | 0.9 GiB in 18 and 12 s |

    After both imports, replaying the rest of the log gave the root of the store that exported.
  - **A small store shares almost nothing.** Until about 150 to 200 MiB, each export copied
    everything, since level 1 was rewritten in between. The gain grows with the levels below it.
  - Exporting the same root again copies no table.

### Pauses

Pacing counts bytes, never time, because a clock would break determinism. Time is a target that the
preset is measured against.

- **Targets,** for the preset: 2 ms at the 99th percentile for `apply` with ordinary records, and
  100 ms for a checkpoint record.
- *Measured* with `trial/`: 8 GiB of records of about 2 KiB each, with keys spread evenly, and
  memory limited to 1 GiB so that reads reach the disk. The machine is an `i7i.4xlarge` with ext4.
  EBS is a gp3 volume with 16,000 IOPS and 500 MiB/s. "None" keeps the files in memory, without the
  limit. This was before `8e5b59c`, which spread out what an ordinary record waits for.

  | milliseconds, half within / 99% / worst | NVMe | EBS | none |
  |---|---|---|---|
  | `apply`, ordinary record | 0.04 / 0.43 / 167 | 0.04 / 1.3 / 209 | 0.03 / 0.10 / 140 |
  | `apply`, checkpoint record | 642 / 1,648 / 1,854 | 1,316 / 3,778 / 4,267 | 451 / 1,097 / 1,196 |
  | `publish` | 16 / 21 / 22 | 29 / 35 / 36 | 15 / 24 / 25 |
  | `get` | 0.30 / 0.88 / 1.4 | 1.0 / 2.7 / 9.6 | 0.08 / 0.13 / 0.64 |
  | the whole run | 581 to 586 s | 1,158 to 1,166 s | 397 s |

  The disks alone, with `trial/disk.sh`:

  | MB/s | NVMe | EBS |
  |---|---|---|
  | read 16 KiB blocks anywhere: 1, 16, 64 at once | 125, 2,319, 4,267 | 21, 262, 262 |
  | write 8 MiB and sync: 1, 4 files at once | 1,828, 3,367 | 524, 524 |

  - **Ordinary records meet their target** on both disks. But about one in a thousand waits for
    tables to be built and synced.
  - **Checkpoints miss theirs even without a disk,** by a factor of 4.5 at the median. Such a record
    does the rest of its cycle's compaction at once, on one thread. So better use of the disk cannot
    reach the target alone: a checkpoint has to compute less, or on more threads.
  - **Computing is most of the run on NVMe,** and about a third of it on EBS.
  - **Small reads one at a time are what EBS is worst at.** Tables of 8 MiB fill it even when
    written one at a time, since Linux splits each into many requests.
  - **Bytes written agree with `Store.traffic`** to within 1%: it says 116,228 MiB, and the program
    wrote 115,277 MiB. Keys that share prefixes take less room than is counted. That is 13.9 bytes
    for each byte received.
  - **Memory** peaked at 258 MiB, which includes the program's own list of times. **Disk** use peaked
    at 6,324 MiB, for a store of 5,975 MiB at the end.
  - **Decision:** `publish` stays a call that the caller makes, without a thread of its own. It is
    not what makes a checkpoint slow. Even without a disk it takes 15 ms. Since then a
    [loan](#lending-the-work-out) does it too, for callers that have a thread for that.
- **The byte bound is far above them.** *Calculated* from `engine/config.blood`, a cycle of the
  preset may read 3,908 MiB, about 122 bytes for each byte the memtable holds. A checkpoint record
  may have to do all of it at once: about 14 seconds, *estimated* from the 300 MB/s that the run
  without a disk wrote. One 4 MiB record may be charged about 1 GiB. Typical work is far lower: see
  the measurements above.

Working ahead shortens most checkpoints, but not that bound: a checkpoint that comes right after the
last one still does a whole cycle's work. *Measured* on another machine with 2 GiB of records and no
disk, it took the median checkpoint from 138 to 39 ms and the worst from 447 to 401 ms. An ordinary
record took 0.08 ms instead of 0.03 ms at the 99th percentile. Not freeing the old memtable at once,
and not reading the flush back, then brought the median to 22 ms. All of that was at four times the
pace that compaction must keep.

**Decision: work ahead at twice that pace.** A faster one helps checkpoints, but puts the work of a
cycle in one place, where records queue behind it. *Measured* with the comparison's workload on
NVMe, 4,000 records a second and 400,000 of them, from when a record arrives until it is committed.
The checkpoints are from `trial measure`, with 1.5 GiB of records and no disk:

| milliseconds | four times | twice | no faster |
|---|---|---|---|
| record, 99% / 99.9% / worst | 6.7 / 15 / 21 | 3.1 / 11 / 21 | 2.7 / 9.4 / 21 |
| checkpoint, half within / worst | 20 / 374 | 28 / 364 | 84 / 369 |

**Checkpoints that come faster than a cycle fills are what is expensive.** Such a record ends the
cycle early, and the cycle still rewrites every level 1 table that it has keys for. *Measured* on a
shared machine with the comparison's workload, 300,000 records of about 900 bytes and a helper. A
cycle that nothing ends early has about 33,000 of them:

| one checkpoint in | written for each byte received | `apply` of a checkpoint, half within |
|---|---|---|
| none | 3.3 | |
| 30,000 records | 3.6 | 73 ms |
| 10,000 records | 8.4 | 369 ms |
| 3,000 records | 25 | 528 ms |
| 1,000 records | 74 | 604 ms |

So ask for one when the log goes quiet or a snapshot is due, and not on a short timer. Restate takes
a snapshot after an hour and 100,000 records at the earliest, unless it is told otherwise, which
adds next to nothing.

If a caller needs them more often, the third of these steps helps most with the bytes. For pauses,
try them in order. The first two leave the protocol alone:

1. **A smaller preset.** The bound falls with the sizes, but not far enough alone. With a 4 MiB
   memtable, a 16 MiB level 1 and 1 MiB tables, it is 1,088 MiB, or about 4 seconds by the same
   estimate. The memtable cannot be smaller than the largest record, 4 MiB. Smaller cycles also
   write a manifest more often and may need another level.
2. **A tighter budget.** `config_level_work_max` adds 6 to the growth factor. The proof also goes through
   with 5, which would lower the preset's budget by 7%, but not with 4.
3. **A checkpoint that ends a cycle without finishing its compaction.** Even a
   [seal](#records-that-do-not-wait) waits for that. A checkpoint could write the memtable into one
   more flush table, and leave the cycle's budget and compaction as they were. Reads would then look
   at several flush tables. This changes the protocol, so it waits for a caller that needs
   it, but it is cheapest to do before there are stores to keep.

**What ordinary records wait for.** No record builds a whole table, or a cycle's memtable, any more:

- A table is written in four pieces while it is built, and synced once when it is whole. The last
  piece also gives the file its name.
- The memtable of a cycle becomes tables over the first sixteenth of the next one.
- Publishing a root does not delete the files that it lets go of. It queues them, and each ordinary
  record then deletes one, unless another thread is changing files. A loan deletes all that are
  queued when it is lent. Those still queued when a record or `publish` finds the next root published
  are deleted then, unless another thread is changing files, so that files do not build up.

What is left is the sync of a table file, and the compaction that is due. Moving it to `publish`
would only move the pause there. A [loan](#lending-the-work-out) takes all of it off the thread that
applies records.

When no record is about to come, the caller can call `publish` again. With no new root to make
durable, it deletes all queued files, but stops as soon as another thread is changing files. A table
that a snapshot held when the root was published is not queued. Its file waits for the next
published root, even if the snapshot is released before.

## Assurance

The third column no longer waits for production. Most of it is being built now, beside M3: see
[Stronger checks](#stronger-checks). A row's second and last columns change only when a check runs.

| claim | now | required before production | coverage today |
|---|---|---|---|
| The caller never trims a record it still needs | exhaustive check of a model, and of the store against it | same | logs of up to 6 records, 3,257 states; the store takes every step of those with up to 4 records |
| A published root is always readable after crashes | exhaustive check of a model; random runs of the store followed in it, with power losses | same | 3 cycles, 2 crashes, 429 states; 800 runs |
| A reported root survives failed syncs, restarts and power loss | exhaustive check of a model, and of the store against it | same, plus the test steps in `FAULTS.md` | one publication, 3 faults, 223 states, and the store takes every step |
| A reported export survives later exports, failed syncs, restarts and power loss | exhaustive check of a model, and of the store against it; random tests with faults | same, plus steps 5 and 6 of `FAULTS.md` | one export on top of two, 3 faults, 1,232 states, and the store takes every step; every fault at every step of an export and of an import; kills on LazyFS; lost power at every flush on ext4, XFS and Btrfs |
| A store made from an export gets the same roots | random tests | same, on large stores of a real workload | logs of 1,400 records; two workloads of 4 and 5 GiB |
| With one faulty replica, no replica adopts a wrong result | exhaustive check of a model; the protocol is not built | same, plus conformance | one job, three replicas, one death, one restart, 11,111 states |
| Every record becomes durable, even on a quiet log | exhaustive check of a model, under fair scheduling | same, plus simulation | 3 cycles, 2 crashes |
| Same records, same root hash | by construction for the whole `xf` package (its tests call the store without providing I/O, a clock or randomness, so they stop compiling if it asks for one); random tests of whole stores | same, plus a run on every supported platform | crashes, early work and readers at random; six key orders; random configurations; equal roots on x86-64 and on emulated ARM64 |
| Reads match the records applied | random tests against a sorted map | same | point reads and scans in both directions, two operators, logs of 1,500 records |
| Merging in any grouping gives the same reads | random tests with an order-sensitive operator | same, plus `operators_obey` on generated inputs for every operator in use | as above |
| A transaction reads its own writes, and how records are grouped into transactions does not change a root | random tests against a sorted map, against a store without transactions, and against RocksDB; 13 planted bugs, all caught | same, on a recorded log of Restate's | logs of 6,000 records, up to 60 in a transaction, with nested save points |
| Snapshots never change, and never change a root | random tests, a simulation of readers beside writers on a faulty disk, and a search for one order of all calls that explains what threads saw | same | snapshots held for the whole run; 40,000 simulated runs, and 14 planted bugs, all caught; 20 histories of three threads |
| Compaction work per cycle and per record is bounded, and so is the backlog | the cycle's bound by construction, asserted; the record's and the backlog by proofs in Lean of a model, `proof/budget.lean`, whose results `proof/run.sh` compares with the code's; the record's is asserted too; all by random tests | the same | the proof takes from the code that tables are no larger than `config_table_bytes_max`, that merging adds no bytes, and that a job stops within two entries of where it was told to. Tests: six key orders, with none, some or many checkpoints; random configurations with small records |
| Corruption is always reported | every byte of a small store damaged in turn; random changes under a valid hash | same, on real files | one store |
| Old formats stay readable | a kept store and export in `disk/golden/`, which open with a pinned root and reads, and which the code still writes byte for byte | same for every format version that is in use | one small store of the current format; a store of any other format is refused and left alone |

Each model has planted bugs that it must catch. They show that the properties can fail. The engine's
tests were checked the same way: 16 deliberate bugs were put into it one at a time. Tests caught 14.
The other two wasted space without giving wrong answers, and assertions now catch both.

### Trusted computing base

- **The Blood compiler and runtime.** They are pre-alpha. The log makes the store rebuildable, which
  limits the damage, and tests run on both of Blood's engines where they can.
- **`pkg/verify`,** for every model result.
- **BLAKE3,** in that two different tables never share a hash.
- **The file system,** in that a synced file and a renamed manifest survive a crash. The models
  assume that publishing a manifest is atomic.
- **The caller's merge operator and filter.**

## Alternatives considered

| decision | rejected | why | reconsider when |
|---|---|---|---|
| Start a new engine | Extend Blood's `pkg/kv` | About 12,000 lines, with its own log. Its compaction appears to run in whole steps after a flush. | We need most of its features. |
| Flush at the end of each cycle | Keep the frozen memtable only in memory, as TigerBeetle does | One extra write per byte buys a root that covers every record in its cycle, and a single recovery path. | Disk writes turn out to be the limit: merging the frozen memtable straight from RAM into L1 would cut ~1× WAF (~25% fewer writes) in exchange for ~0.5 extra cycle of external log retention and longer frozen-memtable residency (~96 vs. ~67 MiB reservation at default `Config`), worth co-optimizing with external log retention (e.g. Restate/chine loglet) on a future format bump. |
| End cycles by bytes, records or a checkpoint record | A fixed number of records, as in TigerBeetle | Our records vary in size, so a fixed count does not bound memory. | Never, while sizes vary. |
| Snapshots pin tables | Keep old versions in tables, as RocksDB does | A local reader would change what compaction writes. | Never: it breaks determinism. |
| Name tables by content | Number them | Hashes give verification, sharing and comparison at once. | Hashing shows up in profiles. |
| Operators are a service | A trait, which the compiler keeps pure | Only a service can call operators written in Rust. | Blood lets a trait call foreign code, or all operators we need are written in Blood. |
| `combine` is required | Keep lists of operands | Bounds the entry for each key and keeps `merge` simple. | An operator we need cannot implement it. Restate's operator for virtual-queue metadata could not, but Restate can write the full value instead: see [M2.5](#m25-can-restate-use-it). |
| Filter only at the bottom | Filter at every level, as RocksDB does | Dropping a value higher up could expose an older one. | Garbage takes too much space. |
| Whole-store manifest | Log of manifest changes | One small file to verify, copy and compare. | Stores grow past about 100 GiB. |

## Milestones

Each one answers a question. If the answer is no, we stop and rethink.

| | build | done when | status |
|---|---|---|---|
| **M0** | This note and the first two protocol models | The design is reviewed. | written, review pending |
| **M1** | In-memory engine with sliced compaction, snapshots, merge operators and filters | The same log gives the same root hashes, whatever else happens to a store. Compaction work and backlog stay within fixed bounds. | done |
| **M2** | Files, publishing, recovery | It survives a crash at every step, and seeded storage faults. Bytes written, the longest `apply`, and peak memory and disk use are measured on real files. See [Pauses](#pauses) and [FAULTS.md](FAULTS.md). | done; checkpoints miss their target |
| **M2.5** | A trial of the fit with Restate: `xf` embedded in Rust, and an audit of the partition store | See [below](#m25-can-restate-use-it). | done: Restate can use it, with the changes listed there |
| **M3** | A run beside RocksDB in Restate's partition store: every write goes to both, and reads are compared | On a real workload, the reads of the state machine agree. They still agree after a restart and a replay. The log shows which reads were not compared. | next |
| **M4** | Restate's replicas write the same bytes | Three replicas of one partition reach equal roots at the same records. Every write that Restate makes to the store is in the log. The configuration and the operator version change through a log record. | |
| **M5** | Move a partition, and so a tenant that has one of its own, to another cluster: exports from Rust, and limits for many small stores. See [TENANTS.md](TENANTS.md) | A partition is exported while it runs, stops at a record, and goes on in another cluster from the same root. Only the last export and the import make it wait, and we know for how long. A crash at any step leaves one owner. A process with 1,000 mostly quiet stores stays within a memory limit that we set first. | started: exports and imports work, from Rust too |
| **M6** | Overflow to object storage | A new process opens a large store after fetching only the manifest and upper levels, then reaches the same root hash. A running store keeps its write bounds while its deepest level is remote, and replicas store each table once. A corrupt table is replaced by a verified copy from another replica. **Naming/GC requirement:** pure `<blake3(tail)>.table` names carry a delete-vs-recreate ABA hazard on shared object storage if delayed GC deletes hash `H` after identical entries later recreate `H`; M6 must either make GC generation-aware or include a monotonic creation LSN/epoch in object keys so names are never reused across deletes. | started: a new process can import a store from a directory, but copies all of it first |

**Why this order.** M3 needs nothing from the later ones, and tells us whether `xf` is right for
Restate at all. M4 comes next because sharing tables and adopting results only work if replicas
write the same bytes. Today Restate's need not: each node chooses some storage features for itself.
M5 comes before M6 because it needs little that is new, and its exports are the first step to object
storage.

**Beside these:**

- *Done:* the model of adopting results. M6 can start without it: see [Object storage and
  sharing](#object-storage-and-sharing).
- *Now:* [stronger checks](#stronger-checks). They do not wait for production, because each is
  cheapest while the layout of files can still change, and because they guard every later change.
- *Now, pauses first:* [speed](#speed).
- *If M3 shows values that need it:* large values in files of their own. See
  [TENANTS.md](TENANTS.md#large-values).
- *Before M6:* decide how to [delete shared tables](#deleting-shared-tables).
- *Only ideas:* [speculative near future](#speculative-near-future).

A throughput target comes later. For pauses, see [Pauses](#pauses).

### Stronger checks

A rule that a program checks is kept. A rule in prose is forgotten, by people and by agents. So each
of these ends as a command that passes or fails, and a failure can be replayed.

**Is the store correct?**

| build | done when | closes |
|---|---|---|
| Conformance of the models with the code | **Done:** `disk/tests/*_conformance_tests.blood`. The real `Store` and `Export` take every step of the models of publishing, exports and the contract with the log, and end in the same states. For the life of a root, whatever random runs show is among the steps that the model allows. A model with any planted bug fails, and so does a store with one. | a model that stays green while the code drifts |
| A simulator with one seed | **Done:** `disk/tests/simulation_tests.blood`, and `trial/simulate.sh` for many seeds. Two stores, the threads that work on what they lend out, their snapshots, scans and exports, and faults and power losses, take turns in an order that the seed decides. Turns change around each call to the disk and around the lock of a store, inside of it too, and only a thread that asks for a lock which is taken waits for it. A change of files without the lock, a deadlock, and threads that never end stop the run with its seed. `disk/tests/every_order_tests.blood` takes one publish of a store beside its helper, and tries every order with up to two forced changes of turn, without a fault and with a failure of each sync. Each snapshot sees exactly the records that were applied when it was taken, both stores reach the roots of an undisturbed one, and the seed alone replays a failure. | rare orders of events that tests with real threads miss |
| Fuzzing | **Done:** what decodes bytes, which is manifests, tables with their filters, compressed blocks, names of roots, and batches from Rust, in `trial/fuzz.sh`; and any calls through the C interface, with operators that panic, in `trial/boundary.sh`. Two stores with different local settings, compaction schedules and faults get the same log in the simulator, and reach equal roots and the same reads as a sorted map. | bad input, and local settings that leak into a root |
| Replay of `dm-log-writes` | **Done:** `trial/replay.sh`, by hand on a machine on which we are root. The store opens from what the disk held at each flush, on ext4, XFS and Btrfs. This is step 5 of [FAULTS.md](FAULTS.md#what-a-lost-disk-holds). | file systems that differ, which LazyFS cannot show |
| A proof in Lean of the compaction budget | **Done:** `proof/run.sh`. For every configuration that `validate` accepts, the backlog stays bounded. This covers the constant in `config_level_work_max` and levels whose size changes. So does the work of a single record. Limits, goals, chosen tables and what is due are compared between the code and the proof's model on 12,000 random cases. | the one bound that rests on random tests |

**Do changes keep it so?**

| build | done when | closes |
|---|---|---|
| A gate before each commit | **Done:** `gate/run.sh`. One command checks the rules that [TOOLCHAIN.md](TOOLCHAIN.md#enforcement) leaves to review. | rules that drift |
| Mutation testing | **Done:** `gate/mutate.sh`. It plants bugs in the modules that hold data. Each is caught, or is on a list with a reason. | tests that pass whatever the code does |
| Pinned regressions, and a check for weakened tests | **Done, in the gate:** each bug that was found is in `gate/bugs.tsv` with the test that would catch it again, and a change that removes a test or an assertion says so. | a test edited until it passes |
| Stores of each format version, kept in the repository | **Done:** `disk/tests/golden_tests.blood`. Each opens with the pinned root and reads. A change to stored bytes fails without a new version. | a format that changes by accident |
| A record of benchmarks | **Done:** `compare/ledger.sh` and `compare/ledger.tsv`, by hand on the benchmark machine. Each entry names its commit, and counts what does not depend on the machine's mood: instructions, system calls and bytes, for each log record. | slow decline, hidden by noisy timings |
| Allocation budgets | **Started:** `engine/tests/allocation_tests.blood`. Each hot path gets a test with a budget when it is optimized. | copies that come back |

Three limits. A conformance check covers the traces it ran, not all of them. The proof covers a
model of the budget, not the Blood code. And replaying a block device needs a machine on which we
are root.

### Speed

In this order, each measured on the recorded workload in [`compare/`](../compare/README.md):

1. **Pauses,** which `8e5b59c` made 10 to 20 times as short on NVMe: see
   [FINDINGS.md](../compare/FINDINGS.md#pauses).
2. **Changes that leave stored bytes alone:** build, hash and sync tables on another thread, and
   [keep files open between reads](../compare/FINDINGS.md#with-files-kept-open). Both are done. None
   may change a root. Blood's BLAKE3 is vectorized already.
3. **Bloom filters and block compression,** in one new format version. Done, and what they gained is
   in [FINDINGS.md](../compare/FINDINGS.md#compression-and-filters).

**The first two targets after 0.0.1,** in this order. 0.0.2 has steps 0–6 of target 4: `Env`, the
shared cache, the accounted memory pools, and formats `XFM6` and `XFT4`. 0.0.3 adds
[memtables that stores share](STATIC_MEMORY.md#23-memtables-that-stores-share), and format `XFM7` for
a fix to [what a level should hold](#choosing-what-to-compact). 0.0.4 and 0.0.5 add [records that do
not wait](#records-that-do-not-wait), and change no format. 0.0.6 adds `XFT5` with larger
filters, `XFM8` with [where the first cycle starts](#stores-that-take-turns), sharded read-mostly
locks, lock-free `Reader` clones, chunked compaction reads, `Scan::peek`, and `Store::config`.
0.0.7 moves the toolchain to Blood 0.0.30, adds `Store::read_config` to read verified manifest
configs without opening the store, simplifies `RunReader` chunk state, splits `disk/turn` and
`disk/open`, and records AWS Graviton5 local NVMe benchmarks while keeping `XFM8` and `XFT5`.
0.0.8 adds `XFM9` and `XFT6`: tombstone-heavy compaction priority within the existing proved
level work budget (`proof/budget.lean`), dynamically anchored prefix compression for `Table.tail`
block indexes, bidirectional read-ahead coalescing, and an in-memory performance nemesis
(`trial/nemesis.sh`). Step 7
is optional: see
[STATIC_MEMORY.md](STATIC_MEMORY.md#10-remaining-plan-step-7). Target 5 is not started.

4. **Less memory with many stores in one process.** 24 stores took 6.2 GiB at most, and RocksDB 3.0
   to 3.3: see [FINDINGS.md](../compare/FINDINGS.md#many-partitions). The stores should share one
   budget, but only what is local may depend on it:
   - **Share the cache.** That is safe and built (`engine/cache_shards.blood`). Blocks go by their
     hash, and what is held never changes a root.
   - **Never let the budget end a cycle.** RocksDB flushes a memtable when all databases together
     hold too much. Here the record at which a cycle ends decides the bytes of the root. The other
     stores on a node, and how far each of them is, differ between replicas. So replicas would end
     cycles at different records. Reads would stay right, but equal logs would no longer give equal
     roots, and comparing replicas, sharing tables by name and adopting results rest on that.
   - **Memtables can shrink only through the log or the configuration.** A leader that is short of
     memory can log a checkpoint record, which ends the cycle at the same record everywhere. Early
     checkpoints [write far more](#pauses). Or all replicas use a smaller `memtable_bytes_max`.
   - **The cache alone closes at most half of the gap.** 24 caches of 64 MiB are 1.5 GiB, and the gap
     is 2.9 to 3.2. That is *calculated*, for full caches and none in their place, so a shared cache
     of a useful size gains less. Two memtables for each store are up to 1.5 GiB more.
   - **A quarter is memory that the allocator holds and nobody uses,** and blocks of the cache take
     23% more than it counts: see [what the memory is](../compare/FINDINGS.md#what-the-memory-is).
     Both may be cheaper to fix than sharing a cache. On EBS the memory also costs speed, because it
     is missing for [Linux's cache of files](../compare/FINDINGS.md#why-ebs-is-slower).
5. **Filters on key prefixes, for scans.** With a store eight times as large as memory, `xf` does
   1,850 records a second on EBS and RocksDB 2,390, which is 22% less for the whole workload: see
   [FINDINGS.md](../compare/FINDINGS.md#a-store-larger-than-memory). A scan takes 1.1 ms there,
   against 0.6. For each transaction, scans take 0.35 ms longer than in RocksDB, and all of it takes
   0.24 ms longer. So scans are more than the whole gap, but that filters are the reason is only
   *probable*. They would help each scan that can skip a table, not only those that find nothing.
   They change stored bytes, so they need a new format version, and every replica has to take the
   same prefix of a key. They also stay in memory, which works against target 4.

**The direction since 0.0.3: write fewer bytes.** Its order beside target 5 is not decided. With 24
stores at full speed on EBS, `xf` at `00b32c7` [probably waited for the
disk](../compare/FINDINGS.md#24-stores-at-full-speed) and not for the CPU: it moved 4.6 KiB for each
record, and RocksDB 2.0 before it caught up. Its files were also a third larger, 26,600 MiB against
19,874. There are three parts:

- **Done in 0.0.3: a smaller level 1.** Its default limit is 64 MiB, and was 128: see
  [Sizing](#sizing). `xf` writes [19% less](../compare/FINDINGS.md#003-with-a-smaller-level-1) for
  each byte received, in one store and in 24 at a fixed rate. But those 24 stores also read more,
  and 99% of their waits end within 1.18 ms, against 0.77. The cause is not known yet: earlier
  compaction into level 3 and page-cache pressure are untested hypotheses, pending controlled
  reruns. 24 stores at full speed are not measured yet.
- **Deferred: compress harder where data stays longest,** with a codec such as Zstd for the deepest
  level, or with one chosen for each level. An experiment showed that on the data of `compare/` the
  codec and block size of RocksDB explain only [about 62 of the 293
  MiB](../compare/FINDINGS.md#why-level-1-became-smaller) by which the files of `xf` are larger. A
  value there that is longer than 16 bytes is half random bytes and half a run of `x`. Shorter
  values are all random bytes, and merge operands are stored as the workload gives them. Take this
  up again if values from a real deployment compress much better with it than with LZ4. Then smaller
  files would save write bandwidth, disk, page cache, and space for exports and snapshots in cloud
  storage. The cost is CPU time.
  - *It must be deterministic.* Replicas store what the compressor makes, so it has to give the same
    bytes on x86-64 and ARM64, and with every build. If Zstd cannot promise that, we do not use it.
  - *It changes stored bytes.* So it needs a new format version, and golden files. The codec of each
    level belongs in the configuration that all replicas share, and in the job key of an [adopted
    result](#object-storage-and-sharing).
- **Open: tune the length of a cycle and the growth of the levels** (`memtable_bytes_max` and
  `level_growth`) for fewer bytes written. A longer cycle flushes and compacts less often, but each
  store then reserves more memory. A smaller growth rewrites less at each level, but may need more
  levels. Both change roots, so all replicas must use the same values. In the runs of one store under
  [Sizing](#sizing), a memtable of 64 MiB beside the smaller level 1 brought 3.68 bytes written for each
  byte received down to 2.95. The process took about 37 MiB more memory.

Measure each part alone, with one store and with 24, on NVMe and EBS.

### Speculative near future

**Ideas, not commitments.** Nobody works on these, and each may turn out not to be worth it. Most
come from Neon, an outside reviewer, on 2026-12-24. We compared what they say about `xf` with this
repository on that day.

**More confidence**

| idea | why | worth it if |
|---|---|---|
| Release what a store that trapped still holds. | It can be opened again. But its memory stays taken, and a trap during `create` or `open` leaves the directory locked. | a host has to restart because of it |
| Counters for the host, and a tool that inspects and checks a store, and finds the first key at which two roots differ | The Rust binding tells only how far a store is. Different roots do not say which rows differ. | the next difference between replicas takes hours to find by hand |
| Compare roots on ARM64 with `disk/golden/`, and again with each version of Blood | Roots were equal once, on emulated ARM64. A compiler could change that. | Restate mixes both, or Blood changes its code generation |
| Shadow a real cluster, in which RocksDB answers | The run beside RocksDB took one hour, with a made-up load, on one kind of machine. | M3 passes, and before anything relies on `xf` |

**What RocksDB or Restate has, and we lack**

| idea | why | worth it if |
|---|---|---|
| Change the format through a log record, as M4 does for the configuration and the operators | A new version refuses stores of an older format, so an upgrade needs a new store. | a store must outlive a change of format: before production |
| Delete a range: in slices that are logged, or with one entry that covers it | Restate deletes ranges in six places. Slices need nothing from `xf`. | slices make a migration too slow: see [question 4](#open-questions) |
| Check tables that nobody reads, in the background, and repair them from a replica or an export | Damage there shows only when an export copies the table. M6 repairs tables, but only once something notices. | stores have data that is read less than once a month |
| Scans that jump to a key, and reads of many keys at once | Restate does both. Today each jump is a new scan, and each key a call. | they show up in a profile of M3 |

**Experiments**

| idea | why | worth it if |
|---|---|---|
| 24 partitions on one machine, against 24 RocksDB stores, with a pool of helper threads that they share | We measured one partition, whose helper had a CPU to itself. | the helpers wait for each other, and pauses grow |
| Direct I/O, and reading ahead or in parallel for scans, with data that does not fit in memory | A scan reads one block after another. Reading ahead for *compaction* was tried and [left out](../compare/FINDINGS.md#unfinished-work). | scans on EBS get much faster, and pauses do not grow |
| Leave the flush and level 1 uncompressed, and move tables with many deletes first | Those tables are soon rewritten. Deletes hide data that still takes space and time. | runs of 5,000,000 records or more get faster. Both change roots, so a new format has to pay off. |
| TigerBeetle's LSM as a second yardstick, with fixed records of 128 bytes, driven as its forest fuzzer does | It is deterministic too, so it shows what that costs when done well. RocksDB cannot. | it is much faster at the same work, and we can say why |
| Move existing data over: convert one RocksDB snapshot to a root for all replicas, or put `xf` over a frozen RocksDB and rewrite it by key range, at fixed records of the log | Restate's partitions have data already, and replicas must start from equal bytes. | M3 says yes. Converting a snapshot is simpler, so the other needs a store that takes too long to convert. |

**Only if a need shows up**

| idea | why | worth it if |
|---|---|---|
| Commit the oldest records of a transaction, and keep the rest | A caller whose state runs ahead of its committed log could then keep that part in a `Transaction`. It changes only the Rust binding: see [SURVEY.md](SURVEY.md#state-that-is-ahead-of-the-committed-log). Parked on 2026-12-25. | a caller applies records before they are committed |
| Cut a store by key range | It splits a shard, or restores one tenant, and gives every replica the same root. It is [worked out on paper](TENANTS.md#what-happens-to-each-table). Parked on 2026-12-25. | a caller splits shards, or keeps tenants together that must be restored alone |
| A watermark for the filter, raised by the log | Values could expire at the same record on every replica, without a delete for each. It is [specified](#a-watermark-for-the-filter), and undecided since 2026-12-25. | a caller has values that must expire, and too many to delete one by one |
| Large values in files of their own, named by content | Compaction then stops rewriting them: see [TENANTS.md](TENANTS.md#large-values). | M3 shows many values of more than a few KiB |
| Replicas adopt each other's compaction results | It saves CPU time. But a wrong result that all adopt leaves their roots equal, so two others must agree first: see [Object storage and sharing](#object-storage-and-sharing). | compaction is a large part of a node's CPU time |
| Let several readers use one open file at once, with a count of who does | A reader takes the descriptor out of `disk/open_files.blood` and puts it back. If another one wants the same table meanwhile, it opens the file again and closes it afterwards. | a profile with several reading threads shows time in `open` and `close` |

### M2.5: can Restate use it?

Restate's workload is a reference calibration, not the specification. `xf` does not copy RocksDB's behaviour to suit it.
But an answer of "no" here would change the design or stop the project, so it comes first.

Done when:

1. A multithreaded Rust program runs `xf` with merge operators written in Rust. Reads run beside
   writes. A trap in Blood, and a panic in an operator, each stop the store and are reported.
2. Every merge operator, filter and range delete in the partition store has a written answer: it
   fits, Restate changes, or `xf` changes.
3. The real sizes of keys, values and batches are known. Restate already measures its write batches,
   in `restate.partition.write_batch_size.bytes`. Replaying a full trace waits for M3.

For item 3, a leader's batch is about 1 KiB on average in a typical deployment, and 4 to 8 KiB in busy
ones. Followers' batches average 60 to 140 KiB. Recording one partition gave keys of 16 to 66 bytes,
values of up to about 1 KiB, and about 900 bytes of writes for each log record.
[`compare/`](../compare/README.md) replays that recording against `xf` and RocksDB.

What reading Restate's code has shown so far:

| Restate today | answer |
|---|---|
| One column family per partition; operators and filters are chosen by a key prefix | fits: `Operators` receives the key |
| Index backfills and online migrations write in local slices, at a different pace on each replica | Restate changes: each slice becomes a log record |
| Some state is local to a replica, such as the seal marker, job history and a count of bytes written | Restate changes: a separate local store |
| The filter compares expired migration jobs with the wall clock | Restate changes: job history leaves the store, or a log record deletes it |
| The virtual-queue operator has no partial merge, and fails when no value exists. A random choice on each replica can replace a merge with a full write | Restate changes: it always writes the full value, as it does by default, and drops the operator and the setting |
| The blob operator turns an update to a missing blob into a header longer than the update | Restate changes: missing and dead blobs become an empty value, which `keep` rejects |
| The gauge operators fail on overflow and on negative totals | Restate changes: wrapping arithmetic. Their sizes fit |
| Range deletes in six places: moving old journals, state, promises and locks to new tables, dropping an index, and rewriting the list of migration jobs | Restate changes: it scans and deletes in logged slices. None is part of handling a request. A migration commits its delete together with a marker today, so the marker has to follow the last slice |
| One transaction spans up to 32 log records by default, whichever have arrived, and its reads see its own writes | fits: see [Transactions](#transactions) |
| A partition's position in the log is written once for each transaction, with the size of that transaction | Restate changes: it writes the position with each record, and keeps the size elsewhere |
| A log record may hold 32 MiB by default; the preset accepts 4 MiB | Restate changes: it splits larger values. Reconsider if its measured batch sizes show that they are common. |

**Embedding in Rust works,** with a caveat about failures. `embed/` is a C interface, and
`rust/` a crate over it, which calls operators written in Rust. Its tests show:

- **Reads beside writes.** Six threads read snapshots while a seventh applies 12,000 records. All
  reads match a sorted map, also when each thread takes its own snapshots at any time. A second
  replica and a store that was reopened reach the same root.
- **A panic in an operator, and a trap in Blood, stop that store only.** The call that failed says
  why: the panic's message, or the assertion with its file and line. Every later call on that store,
  from any thread, gets the same answer. No thread hangs. Other stores in the process go on.
- **The same process can open that store again,** once the host has dropped it, and replay takes it
  to the same roots. The host closes the descriptor that locks the directory, which it got when it
  opened the store. The files are as after a crash, so opening them again needs no rules of its own.
  Only a trap while a store is being created or opened still leaves the directory locked.
- **A store that stops without a trap says why:** the disk is full, it failed, or a table is damaged.
  Reads go on.
- **Sanitizers.** The address sanitizer finds no error, and no leak unless a store trapped. Neither
  do it and the one for undefined behaviour when four threads call the C interface with anything:
  closed and made-up numbers, damaged writes, and operators that panic (`trial/boundary.sh`). The
  thread sanitizer reports races only between accesses in Rust, where it cannot see the
  synchronisation inside Rust's precompiled standard library.
- **Using a store installs no signal handlers.**

What it costs, or does not do:

- **A trap skips cleanup.** The memory of that store stays taken until the process ends: up to its
  memtables, its cache and its table indexes. So a host should not open a store again and again that
  traps each time.
- **A panic can only be caught if the host unwinds.** Restate's builds do.
- **The build needs `blood` and `clang`.**
- **A call across the two languages costs little,** as [From Rust](#from-rust) shows.

## Open questions

1. **Size limits.** A record may write at most 4 MiB, and Restate splits larger values. At 32 MiB,
   with the preset's other sizes, a cycle's bound would rise from about 3.9 to about 8.5 GiB.
   Reconsider if Restate's measured batch sizes show that large values are common. Should one entry
   have a smaller limit than one record? A table's largest size allows for one entry as large as a
   whole record. A separate `entry_bytes_max` would let large batches of small keys through without
   that allowance, but operator results would have to obey it too.
2. **How should write cost be tuned?** After the steps in [Speed](#speed). The options are a
   larger memtable, several memtables merged into one flush, or merging two flushes at once.
3. **Should tables with many deletes move down first?** RocksDB compacts them early. Here a level's
   share bounds how much its deletes can hide, but not how long.
4. **Range deletes.** The answer in [M2.5](#m25-can-restate-use-it) is that the caller scans and
   deletes. Reconsider if a migration then takes too long.
5. **Values the filter never sees.** A table that moves to the bottom without being rewritten skips
   the filter, so its garbage can stay indefinitely. Reads hide it, but it takes space.
6. **Manifest size.** Splitting it into pieces named by content would let unchanged parts be reused.
7. **Several syncs under way at once?** With a [loan](#lending-the-work-out), the store and its
   helper take turns at the disk. EBS could sync several files in the time of one. But then a sync
   could succeed while another has just failed, and rule 2 of [FAULTS.md](FAULTS.md) would need to
   say which data that puts in doubt. The answer for now is no: it would gain
   [12% at most](../compare/FINDINGS.md#what-ebs-still-costs).
