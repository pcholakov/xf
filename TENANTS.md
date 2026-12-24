# Tenants and large values: proposal

**Set aside on 2026-12-24.** The plan on `main` is one store for each partition, and one partition
for each tenant that has to move. This branch keeps the group of stores, its prototype and its
measurements, and is not maintained. One statement below is wrong: 1,000 tenants in a cluster of 24
partitions are not 40 in each. Unless it has a scope, a tenant's data is spread over all partitions.

[DESIGN.md](DESIGN.md) is the design note, and its milestones say when each part comes. What it says
about other systems was read in their code and documents on 2026-12-24. Two reviewers read earlier
versions, and this one answers them.

## What we want

1. Split a store in two, or move one tenant to another partition, without rewriting the data.
2. Serve about 1,000 such tenants in one cluster. With Restate's default of 24 partitions, that is
   about 40 in each, and 60 in an unlucky one.
3. Stop rewriting large values, if they turn out to matter.
4. Keep what `xf` is for: replicas that apply the same log hold the same bytes, and one hash shows
   it.

A key for each tenant is Restate's concern, not the store's: see [Encryption](#encryption).

## A group of stores

A tenant that has to move on its own gets **a store of its own**
inside the partition. All other data shares one store. Together they are a **group**, which has one
root.

- **The group's manifest names the root of each store.** Its hash is the partition's root.
  Publishing it publishes all of them at once.
- **All cycles end at the same record.** This is not optional. Restate reads its state while it
  applies a record. If a crash left one store ahead of another, replay would read rows from the
  future and decide differently.
- **A store at rest keeps its root,** so it costs nothing. For that, the LSN and the cycle have to
  move from a store's manifest to the group's. Today they are in the store's, so its root changes in
  every cycle.
- **Records create, adopt and drop stores.** So every replica does it at the same place. It takes
  effect when the cycle ends: see [Ending a cycle together](#ending-a-cycle-together).

| to do this | what happens |
|---|---|
| move a tenant | A record tells the new group to adopt a store by its root. The tables are the same files, and nothing merges with other data. A replica that lacks them waits, so they are copied first. |
| drop a tenant | A record removes its store from the group's manifest. |
| stop serving a tenant | Its store is no longer read, written or compacted. No other store notices. |

**What it costs** is measured on NVMe, and not on EBS yet: see [below](#what-a-group-costs). For the
40 to 60 tenants in a partition that we aim for, the load runs at 90% of the speed of one store.
What does not work yet is the end of a cycle. The stores share the memory of one memtable, so each
flush is divided among them.

*Considered instead:*

- **One tree, with tables cut where the tenant changes.** Small tenants can share a table, so it
  could serve thousands of them. This was our first version. It has three problems:
  - Tables of a tenant that moves in can overlap one that holds its neighbours, and can put a level
    over its limit, which stops the store for good.
  - Small tables between large ones exceed the limit on tables for each level.
  - It needs a new format and new rules for planning, where a group keeps those of a
    single store.

  Reconsider it if hundreds of tenants in one partition have to move on their own.
- **Independent stores, each with its own root.** They would come back from a crash at different
  records, as described above.
- **A tree for each table and index,** as in Egres. Its unit is smaller than ours needs to be.

### What a group costs

Measured on 2026-12-24 with `8e5b59c` on local NVMe, with
[`compare/tenants.sh`](compare/tenants.sh). One recorded load is spread over more and more stores,
with one more for the partition's own rows. All of them read the same and end with the same
contents as one store. Each figure is from one run. The output is in
[`compare/results/8e5b59c/tenants-nvme`](compare/results/8e5b59c/tenants-nvme).

No group exists yet, so the driver ends all cycles with a checkpoint at the same record, and each
store publishes for itself. There is no manifest for the group, which would add little. There is
no common pace for the work either, and that matters a lot.

The store holds 1.7 GiB and the process has 1 GiB of memory. The figures are for the 400,000
records after it was filled. Except for the first two rows, limits for a tenant's store are those
of the preset times its share of the data.

| | records a second | syncs in a cycle | files | written | process memory | end of a cycle |
|---|---|---|---|---|---|---|
| one store that ends its own cycles | 13,994 | 140 | 261 | 2.5 GiB | 258 MiB | 4 ms |
| one store, ended by checkpoints | 14,212 | 140 | 261 | 2.4 GiB | 254 MiB | 44 ms |
| 20 tenants | 8,062 | 2,740 | 5,961 | 2.3 GiB | 261 MiB | 520 ms |
| 60 tenants | 6,615 | 4,110 | 8,178 | 2.3 GiB | 298 MiB | 928 ms |
| 200 tenants | 6,311 | 5,550 | 8,269 | 2.8 GiB | 394 MiB | 2,562 ms |
| **60 tenants, tables of about 2 MiB** | 12,620 | 800 | 1,356 | 2.1 GiB | 299 MiB | 317 ms |
| 60 tenants, the first with 80% of the data, and limits to match | 10,591 | 1,520 | 2,048 | 2.5 GiB | 283 MiB | 743 ms |
| 60 tenants, the whole preset for each | 4,858 | 1,110 | 485 | 15.8 GiB | 250 MiB | 5,091 ms |

The end of a cycle is `apply` and `publish` in all stores, on average. Nothing else can run then.

- **Sixty stores need tables of a sensible size.** A sixtieth of the preset's 8 MiB makes
  thousands of tables of 256 KiB, each with a sync. With 2 MiB, there are a fifth of the syncs,
  and the load runs at 90% of the speed of one store. The time that cycles take to end accounts
  for the rest.
- **Compaction does not grow with the number of stores,** as long as their limits fit their data.
  If each has the whole preset, everything stays in its first level, and is rewritten in every
  cycle.
- **Memory is no problem.** 60 stores need about 45 MiB more than one, and 200 need 140 MiB more.
- **The end of a cycle is the problem.** At a steady 1,000 records a second, a record waits for 9
  ms at most in one store, and for 392 ms with 60 tenants and tables of 2 MiB. With 200 tenants
  and small tables it is 3 s. The record that ends the cycle writes 59 MiB with 60 tenants. One
  store writes 13 MiB for its flush, so about three quarters is compaction that was left over.
- **Limits that follow from shares break when shares change.** If one tenant of 60 suddenly gets
  80% of the requests, its small memtable ends the cycle of the whole group: 124 times in the run,
  not 11. The group writes 4 times as much, at 2,600 records a second. One store does 13,800 on
  that load.

So 60 tenants in a partition look affordable without the single tree, on the condition that the
group sets the pace for all of its stores. It now
does so in a prototype: see [Ending a cycle together](#ending-a-cycle-together).

### What the engine lacks

A group is more than several stores side by side. Each of these holds for one store today, and
needs a rule for the group:

- **Bounded work.** Each store has a budget of its own, so 200 stores could do 200 times the work in
  one cycle. The group needs one budget, and an order in which stores use it: see
  [Ending a cycle together](#ending-a-cycle-together). The same goes for the memory of running jobs,
  indexes and caches.
- **An end of the cycle that is not a checkpoint.** A store that fills its own cycle writes its
  memtable over the first sixteenth of the next one. A checkpoint record writes it at once, and
  today that is the only way to end the cycles of several stores at the same record. So every store
  would write its flush table within one record, and that pause grows with the number of stores. See
  [Ending a cycle together](#ending-a-cycle-together).
- **Publishing and deleting.** A store publishes its root and then deletes old tables. If the group
  is not published yet, a crash in between leaves a group that names missing files. So the stores'
  manifests are written first, then the group's, and only then is anything deleted.
- **Tables that arrive before the record that adopts them.** Opening a store deletes every file that
  no root names. They need a hold that survives a restart.
- **Who owns a tenant that moves.** The old group has to stop writing before it exports the store,
  and the record in the new group names exactly that root.
- **Snapshots and exports.** Both have to take all stores at the same record. If a reader took one
  store, a record was applied, and then it took another, it would see a state that never existed.

### Ending a cycle together

Status: decided on 2026-12-24, and built as a prototype. [What it costs](#what-it-costs) has the
measurements, and [what the prototype lacks](#what-the-prototype-lacks) the rest. If stores only end
their cycles side by side, that takes 317 ms with 60 tenants, and 4 ms in one store: see [What a
group costs](#what-a-group-costs). There are three causes: compaction that was left over, a flush
for each store at once, and a manifest for each store at once.

**The group has the cycle, and a store only has tables.** One count decides when the cycle
ends and how far it is. All work of all stores stands in one queue, which each record moves on.

1. **Count.** The group adds up the bytes of each record's writes, over all stores, and counts each
   record once. Its limits are those of one store today: 32 MiB, or 65,536 records.
2. **Pace.** The progress of the cycle is the larger of the two counts against its limit, as in
   [DESIGN.md](DESIGN.md#pacing). A store no longer has a progress of its own. The stores' jobs
   stand one behind the other, and a record does the part of the whole queue that is due. It makes
   no difference which stores that record wrote to.
3. **End.** The cycle ends for all stores at the first record that reaches a limit of the group, or
   at a checkpoint record. No store can end it alone.
4. **Publish.** One file has the manifests of all stores, and one sync makes it durable. Each store
   still has a root, the hash of its own part, so it can be compared and adopted alone.

| progress of the group's cycle | what the queue has | what happens at its end, for all stores at one record |
|---|---|---|
| the first sixteenth | the memtable of each store that got writes, on its way into tables | the roots of the stores are defined, and with them that of the group |
| up to a half | the first half of each store's compaction | its results become visible |
| up to the end | the second half of each store's compaction | its results become visible, and the memtables are frozen |

A record that ends the cycle then has nothing left to compact and nothing to flush. A checkpoint
record still does everything at once, for all stores, so Restate should need it only when a log goes
quiet. **A store is at rest** if it got no writes in the last cycle and has no flush table. It then
has no jobs, and keeps its root.

#### What it costs

Measured on 2026-12-24, with the prototype on top of `334912d`, which compresses blocks and has
filters. The load and the disks are those of [What a group costs](#what-a-group-costs), so figures
from the two sections do not compare. Each is from one run, on one thread. All runs of a load end
with the same contents. The output is in [`compare/results/334912d`](compare/results/334912d).

| 400,000 records as fast as they go | NVMe: records a second | longest wait | EBS: records a second | longest wait | written |
|---|---|---|---|---|---|
| one store | 16,545 | 5.7 ms | 8,539 | 25 ms | 1,451 MiB |
| 60 tenants, each store with its own pace | | | 6,073 | 2,033 ms | 1,135 MiB |
| **60 tenants, one cycle** | 16,073 | 6.7 ms | 6,603 | 23 ms | 1,200 MiB |
| one store, and one tenant gets 80% of the requests | 16,831 | 6.9 ms | 8,825 | 32 ms | 1,398 MiB |
| **60 tenants, one cycle, and one gets 80%** | 19,253 | 6.2 ms | 7,759 | 21 ms | 824 MiB |
| one store in a group, tables of 2 MiB | 14,639 | 6.8 ms | | | 1,398 MiB |
| 200 tenants, one cycle | 10,671 | 9.3 ms | | | 2,208 MiB |
| 1,000 tenants, one cycle | 3,515 | 25 ms | | | 9,114 MiB |

| NVMe, 1,000 records a second | longest wait | written |
|---|---|---|
| one store | 6.0 ms | 355 MiB |
| **60 tenants, one cycle** | 6.3 ms | 177 MiB |
| one store, and one tenant gets 80% of the requests | 8.1 ms | 353 MiB |
| **60 tenants, one cycle, and one gets 80%** | 6.6 ms | 181 MiB |
| 200 tenants, one cycle | 9.8 ms | 428 MiB |
| 1,000 tenants, one cycle | 44 ms | 2,167 MiB |

| EBS, 1,000 records a second | longest wait | written |
|---|---|---|
| one store | 25 ms | 355 MiB |
| 60 tenants, each store with its own pace | 1,791 ms | 268 MiB |
| **60 tenants, one cycle** | 20 ms | 177 MiB |
| one store, and one tenant gets 80% of the requests | 32 ms | 353 MiB |
| **60 tenants, one cycle, and one gets 80%** | 19 ms | 181 MiB |

- **On NVMe, 60 tenants cost almost nothing.** They run at 97% of the speed of one store, and a
  record waits about as long. A tenant that gets busy does no harm.
- **On EBS, the waits are as short, but the load runs at 77% of the speed of one store,** or 88%
  with the busy tenant. Smaller tables need four times the syncs, and one store with tables of 2 MiB
  needs as many as 60 tenants. So it is probably the size of the tables and not their number of
  owners: on EBS, one store in a group with such tables takes 5,831 records a second, less than 60
  tenants do.
- **1,000 tenants in one partition are too many.** Each flush of a few KiB rewrites a table of 2
  MiB, so the group writes six times as much as one store. 1,000 tenants in a cluster of 24
  partitions are about 40 in each.
- **The stores have to share a cache.** The busy tenant first had only the part of it that its old
  share gave it. In a rough run on another machine, its reads then took five times as long.

#### What the prototype lacks

- Stores cannot be created, adopted, split or dropped once the group exists.
- No budget of the group for goals: each store has its own. See [Keeping the work of a cycle
  bounded](#keeping-the-work-of-a-cycle-bounded).
- Work cannot be lent to a second thread, so the group publishes and compacts on the thread that
  applies.
- Opening a group does not compare it with the range of the log, and a group that opens on a full
  disk is not tested.
- A store that is alone is not yet a group of one. Both kinds of code exist.

#### Why it is the same on every replica

- **The counts come from the log alone,** and the limits are in the group's manifest. So all
  replicas end the cycle, define roots and show results at the same records.
- **What a job writes depends only on the tables and the memtable that it starts from,** as today.
  Those are the same at the same record.
- **The order of the queue does not matter.** Neither does how much is done early, or on which
  thread. Results stay invisible until their record, and a record that reaches it waits for them.
- **A replica that restarts** opens a root of the group, which is always the end of a cycle for all
  stores. It counts from zero again, and replays the same records.

One thing changes: a store's root now depends on when its neighbours filled the cycle. The same
tenant in two different groups has equal contents, but not equal roots. That is no loss, since only
replicas of one partition compare them, and a tenant that moves takes its tables along.

#### How large a store's levels and tables should be

A store in a group can get a whole cycle's bytes, or almost none. The limits have to allow the
first, and the preset's do. But if each store also *aims* for the preset, a small one keeps all of
its data in level 1 and rewrites it in every cycle. That is the 15.8 GiB in the table above. Limits
that follow from a store's size do not work either: see the tenant that gets busy.

**So the limits stay those of the preset, and only the goal follows the load.** A store's goal for
level 1 is the preset's 128 MiB times its share of the last cycle's bytes, but at least one table.
The goals of deeper levels follow from it. The group's manifest says how many bytes each store got,
so the plan stays a pure function of the manifest. A store that is alone has the whole share, so its
goal is what it is now.

**Tables of 2 MiB for each tenant's store.** With tables of 256 KiB, the load ran at half the speed.
With 8 MiB, a small store rewrites too much for each flush. The size is part of a store's
configuration, so a log record can raise it for a tenant that grows very large.

The table was made before the prototype, with
[`compare/group_model.py`](compare/group_model.py). For the four cases that were measured, the model
gives 1.2 to 1.9 times what was really written, and puts them in the same order:

| | written for each byte: model | measured | read in a cycle, mean and most, in the model |
|---|---|---|---|
| one store | 13.7 | 7.2 | 407 / 482 MiB |
| 60 tenants, limits by size, tables of 2 MiB | 12.1 | 6.3 | 354 / 983 MiB |
| the same with small tables, and one gets busy | 45 | 29 | 119 / 550 MiB, in 12 times as many cycles |
| 60 tenants, the whole preset for each | 56 | 46 | 1,760 / 1,760 MiB |
| **as proposed,** 60 tenants | 11.4 | | 333 / 1,990 MiB |
| the same, one has 80% of the load | 14.0 | | 416 / 889 MiB |
| the same, one gets 80% of the load suddenly | 10.4 | | 302 / 2,041 MiB |
| the same, with tables of 8 MiB | 14.3 | | 427 / 2,617 MiB |
| 200 tenants | 13.0 | | 383 / 2,481 MiB |
| 200 tenants, one has 80% of the load | 21.3 | | 651 / 697 MiB |

So a group should write about as much as one store. The exception is 200 tenants of which most are
nearly idle: each flush of a few KiB rewrites a table of 2 MiB.

#### Keeping the work of a cycle bounded

Stores of equal size tend to fill their levels in the same cycle. That is the 2 GiB above. It is
spread over the cycle, but needs a bound, which is that of one store: about 3.9 GiB with the preset.

- The flush of each store is always merged.
- Then levels above their *limit* shed. Each has the budget that it has today, so none can grow
  without bound.
- Then levels that are only above their *goal* shed, while the group's budget lasts. Those furthest
  above it come first, and ties go to the older store. What is left waits for the next cycle, and
  only costs space.

The first two can together pass the group's budget, but only if many stores are at the preset's
limits at once. With 60 stores, that is a level 1 of 128 MiB in each. The proof in `proof/` is about
limits and not goals, so it should carry over. It has to be extended before this is built.

#### Stores that come and go

A record that creates, adopts, splits or drops a store takes effect when the cycle ends. Halfway
through, a new store would have work whose time has already passed, and that one record would have
to do all of it. A caller that cannot wait sends a checkpoint record. All stores in a group have the
same limits, so a store from a group with other limits needs a record that changes its configuration
first.

#### What this does not solve

- **Tenants share the pace.** A record from a quiet tenant also works for a busy one. Limits for
  each tenant belong before the log, and the group's count of bytes for each store says whom to
  limit.
- **The flush is still one file and one sync for each store.** They have a sixteenth of a cycle,
  about 2,300 records of the measured load. With many more stores, or on EBS, they
  may need a larger part of the cycle, or a second thread. The fraction is a constant that every
  replica has to share.
- **A checkpoint record** is as slow as today's end of a cycle, unless the work was done early.

#### What the engine would need

- `apply` splits in two: write to a store, and move the group's queue on to a given progress. Today
  one call does both.
- The LSN, the cycle, the limits and the root that waits move from the store to the group.
- `plan` takes the goal for level 1 as an argument. Its budget for goals comes from the group.
- One directory, block cache and loan for the whole group. A store that is alone is a group of one,
  and there is no second code path.

The manifest changes, so this needs a new format version. `plan` for one store does not change what
it writes.

*Considered instead:*

- **A flag for `apply` that ends the cycle without a checkpoint.** This spreads the flushes, but a
  small tenant's store has hardly begun its compaction when the cycle ends. About three quarters of
  what the end writes is that.
- **Limits for each store that match its share of the writes,** so that all fill at about the same
  time. But shares change. Measured, one tenant that gets busy makes it five times as slow as one
  store.
- **Each store works when a record writes to it.** No queue is needed, but a store with few writes
  would do all of its work in a few records.
- **One flush table for all stores.** It needs one sync in place of 60. But that file has the data
  of all tenants, so none could move or be dropped until the next cycle has merged it. Reconsider
  it if the syncs are too slow on EBS.
- **Stores that keep a small memtable for several cycles.** It saves rewriting for idle tenants. But
  a root would no longer cover every record before it, and the log could not be trimmed.
- **A goal that follows the load more slowly,** to avoid work when shares go up and down. In the
  model it wrote more: a store that was busy once kept a level 1 that was too large for it.

### Splitting the shared store

Both sides start from the same root and name the same tables. Each side then ignores the rows that
it does not own, and compaction drops them. So a split is a record that puts each side's bounds in
its manifest. Tables with nothing for one side leave its manifest at once.

- **The bounds cannot be one range of keys.** Restate's keys start with their kind, and then have
  the partition key. Blob keys have a time before it. So the caller says which side owns a key.
- **The compaction filter cannot do this.** It is asked only about values, and only once operands
  are merged. Bounds have to apply to every kind of entry, before the operators.
- **Some tables would never be cleaned.** A table that moves down unread keeps the other side's
  rows, and tables of blobs hold rows of both sides. So a cycle also rewrites some tables that cross
  the bounds, within its budget.

### What this means for Restate

- **A scope is the natural tenant.** The partition key of everything in a scope is the hash of the
  scope's name, so a scope is always in one partition, and a split never divides it. It also cannot
  outgrow a partition. Most keys hold only the partition key and not the scope, so that is what
  Restate would choose a store by.
- **Some rows with a tenant's data belong to the partition.** The outbox holds whole invocations,
  with their arguments. Old timers do too. Their keys start with the partition's number and not
  with the tenant. While that is so, they do not move with it. Restate has to change
  this, whatever `xf` does.
- **Restate cannot split a partition yet.** The outbox is one reason that its code gives.
- **A scan over many partition keys** has to merge one scan for each store. Whether a hot path does
  that has to be checked.

## Encryption

**Decided on 2026-12-24:** a key for each tenant is designed in Restate, from end to end, and not in
`xf`. Restate's log has the same data as the store, and so do its snapshots. If only `xf` encrypted,
destroying a key would erase nothing until the log is trimmed.

If Restate seals a payload before it enters the log, every replica stores the same sealed bytes. So
equal roots cost nothing extra, and `xf` needs no keys.

What keeps this easy later:

- **`xf` treats values as bytes.** Operators and filters should need only a small header, and never
  the payload.
- **Sealed bytes do not compress,** so Restate has to compress a payload before it seals it. `xf`
  can still compress keys and metadata, a block at a time.
- **Names are hashes of the bytes in the file.** Should `xf` ever seal its own files, for names and
  other metadata, a replica or object storage could still check them without a key. Sealing would
  have to give equal bytes on every replica, so the usual random salt for each file, as in
  SurrealKV, would not do.
- **A tenant has a store of its own,** so its files hold nobody else's data.

## Large values

**What Restate has.** Since 1.8.2, an experimental option stores the output of an invocation once,
in a blob table, instead of in several rows. It applies from 42 bytes, and only to outputs. So it
removes copies, and is not a store for large values. A blob is an ordinary row. Compaction rewrites
it in the first levels. After that it should mostly move down unread, because blob keys start with a
time. That is reasoning, not a measurement.

**What `xf` could add.** A value above a threshold goes to a **value file** at the flush, and the
table keeps a reference. The files are named by content and belong to one store. The manifest
counts the dead bytes in each. Compaction knows which references it drops, so replicas agree on the
count. A file that is mostly dead is rewritten within the cycle's budget, and an old one stays while
a snapshot, a hold or a root needs it. A merge would not read values, so these files suit object
storage best.

It would start with values that no operator or filter reads. Restate's blobs are not that yet: the
reference count is stored in front of the content, and each change rewrites both.

**It does not lift the limit of 4 MiB for a record.** Restate allows messages of 32 MiB. To store
one, Restate has to split it over several records.

**We have no evidence that this is needed.** The recorded session has values of up to about 1 KiB.
The run beside RocksDB will show what sizes occur, so this waits for it.

## What we took from other systems

| | SurrealKV 1.4.0 | Egres, 2026-12-23 | `xf` |
|---|---|---|---|
| unit | one database, one active key | a tree for each table and index; a tenant is a database | a store in a group |
| memtables | one database, one set | shared by all trees | shared by the group |
| splitting | | a tree splits in place, and both sides name the same files | the same, for a store |
| object storage | no | tables in S3, the log on local disk | planned |
| compaction by replicas | not replicated | one compacts and the others adopt; a cluster is planned for the next release | each one, and tables are shared by name |

Egres's page describes caps on each tenant's CPU, memory and I/O. Its documents say that enforcing
them, and counting memory for each tenant, are still to come. In `xf`, all tenants share a cycle's
budget, so one that writes a lot makes the others wait. The caller can limit that before the log.
The group should count bytes for each store, so that the caller knows whom to limit.

## Questions to answer first

| question | how | what the answer decides |
|---|---|---|
| What does a store for each tenant cost on EBS, and with 200 tenants and larger tables? | `compare/tenants.sh` again. The rest is [answered](#what-a-group-costs). | Up to how many tenants a group works, and whether we need the single tree. |
| Does one pace for all stores remove the pause? | Build [Ending a cycle together](#ending-a-cycle-together) without splitting or moving, and run `compare/tenants.sh`, on NVMe and EBS. It is done when, with 60 tenants, a record waits at most twice as long as in one store at a steady 1,000 records a second, also when one tenant gets busy, and the load runs at 90% of the speed of one store. | Whether the design holds, and how long the flush needs. |
| Can a group publish, adopt, split and drop, and still recover? | A model with crashes, a replica that is behind, a snapshot and a move between two groups, before any code. | The rules above. |
