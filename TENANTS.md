# Tenants and large values: proposal

Status: proposal, not built. [DESIGN.md](DESIGN.md) is the design note, and its milestones say when
each part comes. What it says about other systems was read in their code and documents on
2026-12-24. Two reviewers read earlier versions, and this one answers them.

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
- **A store that got no writes keeps its root,** so it costs nothing in that cycle. For that, the
  LSN and the cycle have to move from a store's manifest to the group's. Today they are in the
  store's, so its root changes in every cycle.
- **Records create, adopt and drop stores.** So every replica does it at the same place.

| to do this | what happens |
|---|---|
| move a tenant | A record tells the new group to adopt a store by its root. The tables are the same files, and nothing merges with other data. A replica that lacks them waits, so they are copied first. |
| drop a tenant | A record removes its store from the group's manifest. |
| stop serving a tenant | Its store is no longer read, written or compacted. No other store notices. |

**What it costs is the open question.** A cycle writes and syncs at least one file for each store
that changed. That should be fine for the 40 to 60 in a partition that we aim for, and is unlikely
to be for thousands. The stores share the memory of one memtable, so each flush is divided among
them.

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

### What the engine lacks

A group is more than several stores side by side. Each of these holds for one store today, and
needs a rule for the group:

- **Bounded work.** Each store has a budget of its own, so 200 stores could do 200 times the work in
  one cycle. The group needs one budget, and an order in which stores use it. The same goes for
  the memory of running jobs, indexes and caches.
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

This is a design question, and has to be settled before a group is built. In a short trial on a
noisy machine, the record that ends a cycle took 34 ms with one store and 116 ms with 61. Better
measurements, on NVMe and EBS, are still to come.

It is not enough to give `apply` a second flag that ends the cycle without a checkpoint. A store
also paces its work by its own progress: the bytes and records of its cycle, against its own limits.
A tenant's store gets a small part of the group's writes, so when the group's cycle ends, it has
hardly begun. What is left of its flush and its compaction then falls to that one record, together
with that of all other stores.

**Proposal:** the group decides both. It adds up the bytes and records of all stores, ends the cycle
when they reach the group's limits, and tells each store how far the cycle is. Then:

- Roots still depend on the log alone, since the group counts only what is in it.
- Work has to reach stores that a record does not write to. The group's order decides which store
  works next, and that order must not change a root.
- The group's root is defined when the last store's flush is written, at a fixed point of the
  next cycle. Until then no store's new root can be published.
- A checkpoint record still does everything at once, for all stores. Restate would need it only when
  a log goes quiet.

*Considered instead:* limits for each store that match its share of the writes, so that all fill at
about the same time. But shares change. A tenant that is suddenly busy would fill its store and end
that store's cycle alone, and the others would still have most of their work left.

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
- **Sealed bytes do not compress,** so Restate has to compress a payload before it seals it. `xf` can
  still compress keys and metadata, a block at a time.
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
| What does a store for each tenant cost? | Replay the recorded session into 1, 20, 60 and 200 stores that end their cycles together. Then again with one tenant that has most of the data. Count files, syncs, bytes on disk with indexes and manifests, compaction work, memory and pauses. | Up to how many tenants a group works, and whether we need the single tree. |
| How does a group end its cycles? | Build the proposal in [Ending a cycle together](#ending-a-cycle-together) for stores side by side, and compare the longest `apply` with that of one store. | Whether the pause stays the same as stores are added. |
| Can a group publish, adopt, split and drop, and still recover? | A model with crashes, a replica that is behind, a snapshot and a move between two groups, before any code. | The rules above. |
