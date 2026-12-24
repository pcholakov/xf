# Tenants, encryption and large values: proposal

Status: proposal, not built. [DESIGN.md](DESIGN.md) is the design note, and its milestones say when
each part comes. What it says about other systems was read in their code and documents on
2026-12-24. Two reviewers read earlier versions, and this one answers them. Nobody who is qualified
to approve the cryptography has reviewed it. That has to happen before any of it is built.

## What we want

1. Split a store in two, or move one tenant to another partition, without rewriting the data.
2. Encrypt a tenant's data with a key of its own. Destroying the key makes the data unreadable.
3. Compress as well as encrypt.
4. Stop rewriting large values.
5. Keep what `xf` is for: replicas that apply the same log hold the same bytes, and one hash shows
   it.

## A group of stores

A tenant that needs a key of its own, or that has to move on its own, gets **a store of its own**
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
that changed. That should be fine for tens of tenants, and is unlikely to be for thousands. The
stores share the memory of one memtable, so each flush is divided among them.

*Considered instead:*

- **One tree, with tables cut where the tenant changes.** Small tenants can share a table, so it
  could serve thousands of them. This was our first version. It has four problems:
  - Tables of a tenant that moves in can overlap one that holds its neighbours, and can put a level
    over its limit, which stops the store for good.
  - A tenant without a key blocks merges that others need.
  - Small tables between large ones exceed the limit on tables for each level.
  - It needs a new format and new rules for planning, where a group keeps those of a
    single store.

  Reconsider it if thousands of tenants in one partition need keys of their own.
- **Independent stores, each with its own root.** They would come back from a crash at different
  records, as described above.
- **A tree for each table and index,** as in Egres. Its unit is smaller than ours needs to be.

### What the engine lacks

A group is more than several stores side by side. Each of these holds for one store today, and
needs a rule for the group:

- **Bounded work.** Each store has a budget of its own, so 200 stores could do 200 times the work in
  one cycle. The group needs one budget, and an order in which stores use it. The same goes for
  the memory of running jobs, indexes and caches.
- **Publishing and deleting.** A store publishes its root and then deletes old tables. If the group
  is not published yet, a crash in between leaves a group that names missing files. So the stores'
  manifests are written first, then the group's, and only then is anything deleted.
- **Tables that arrive before the record that adopts them.** Opening a store deletes every file that
  no root names. They need a hold that survives a restart.
- **Who owns a tenant that moves.** The old group has to stop writing before it exports the store,
  and the record in the new group names exactly that root.
- **Snapshots and exports.** Both have to take all stores at the same record. If a reader took one
  store, a record was applied, and then it took another, it would see a state that never existed.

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
  with the tenant. While that is so, a key for each tenant does not cover them, and they do not move
  with it. Restate has to change this, whatever `xf` does.
- **Restate cannot split a partition yet.** The outbox is one reason that its code gives.
- **A scan over many partition keys** has to merge one scan for each store. Whether a hot path does
  that has to be checked.

## Encryption

### First decide where it belongs

`xf` is one of the places that hold a tenant's data. Restate's log has it too, and so do its
snapshots. If only `xf` encrypts, destroying a key erases nothing: the log still has the data until
it is trimmed.

| | payloads sealed where they enter Restate | `xf` seals its files |
|---|---|---|
| covers | the log, the network, the store, exports | the store and exports |
| does not cover | keys and metadata: names of services and objects, state keys | the log |
| compression | before sealing, one payload at a time | before sealing, a block at a time, which should compress small values better |
| work for `xf` | none | what follows |

Restate would need the first to promise that a withdrawn key erases a tenant. The second adds keys
and metadata. **Recommendation:** decide this before building either. The rest of this section is
for the case that `xf` seals its files.

### The order of steps

Compress a block, seal it, then hash it. Sealed bytes do not compress. Names are hashes of sealed
bytes, so a replica, a scrubber or object storage can check a file without a key.

A store with a key holds one tenant, so no block mixes two. That matters for compression: the length
of a block shared by two tenants would tell one something about the other.

### Sealing must be deterministic

SurrealKV draws a random salt for each file and derives the file's key from it. That is the usual
way, but two replicas would write different bytes and never have equal roots. It also binds a file
to its database, so the file could not move.

`xf` would seal each block so that the result depends only on the block and the store's key:

- The nonce is a keyed hash of the compressed block, under a key used for nothing else. It is stored
  with the block.
- The cipher is AES-256-GCM-SIV ([RFC 8452](https://www.rfc-editor.org/rfc/rfc8452.html)). With
  AES-GCM, a nonce used for two different blocks would break the encryption. Here a repeat shows
  only whether two blocks are equal. The RFC advises against a fixed nonce and recommends random
  ones, so using one that is derived from the content is a point for the cryptographer.
- The tenant's identity and the key's number are authenticated with the block. The group's identity
  is not, so that a store can move.
- Each block grows by 28 bytes: 0.2% of 16 KiB.
- A table's index and a store's manifest hold keys of entries, so they are sealed the same way.

**What the files show:** when a tenant stores the same block twice, how much it stores, and when it
changes. The tenant's identity must be random. If it were a hash of a name, anybody could test for
that name.

*Considered instead:* **one replica writes each table and all adopt it,** as Egres plans for object
storage. Random salts would then work. But replicas no longer check each other, which is why
adoption needs a model first: see [DESIGN.md](DESIGN.md#object-storage-and-sharing).

### Keys

- **Two layers.** A store has a data key. A key service outside holds the key that wraps it. The
  group's manifest has the wrapped key. `xf` asks the caller for keys, as it does for operators, and
  never talks to a key service.
- **Every change of either key is a record** that holds the result. Wrapping is random, so one node
  does it and logs it. A new key is announced in one record and used from a later one, so that
  replicas can fetch it in between. One that has not got it by then waits.
- **A new data key takes effect as compaction rewrites tables.** Quiet tables at the bottom are
  never rewritten, so a cycle must also rewrite some of those, within its budget.
- **A key may be destroyed only after a record stopped the tenant,** and after the published root of
  every replica is past that record. Exports from before it must be gone too. A replica that is
  still behind needs the key to replay, even for rows of others that depend on this tenant's.
  Restate has to track this. If a tenant destroys its key without waiting, replicas that are behind
  have to start again from a newer export.
- **The group's manifest says that a tenant is stopped,** outside anything sealed. A group must open
  and export with such a store unopened, because reading its manifest and indexes takes the key.
- **Memtables and cached blocks are not encrypted.** Nor does this replace encrypting the volume,
  which already covers a stolen disk.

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
| compress, then seal | yes, block by block | encryption is a future plan | yes |
| salt or nonce | random salt for each file | | from the content |
| splitting | | a tree splits in place, and both sides name the same files | the same, for a store |
| object storage | no | tables in S3, the log on local disk | planned |
| compaction by replicas | not replicated | one compacts and the others adopt; a cluster is planned for the next release | each one, then adoption |

Egres's page describes caps on each tenant's CPU, memory and I/O. Its documents say that enforcing
them, and counting memory for each tenant, are still to come. In `xf`, all tenants share a cycle's
budget, so one that writes a lot makes the others wait. The caller can limit that before the log.
The group should count bytes for each store, so that the caller knows whom to limit.

## Questions to answer first

| question | how | what the answer decides |
|---|---|---|
| What does a store for each tenant cost? | Replay the recorded session into 1, 20 and 200 stores that end their cycles together. Then again with one tenant that has most of the data. Count files, syncs, bytes on disk with indexes and manifests, compaction work, memory and pauses. | Up to how many tenants a group works, and whether we need the single tree. |
| Can a group publish, adopt, split and drop, and still recover? | A model with crashes, a replica that is behind, a snapshot, a move between two groups and a key that is gone, before any code. | The rules above. |
| Where does encryption belong? | A decision by Restate. | Whether `xf` seals anything. |
| What does sealing cost? | Time compression and AES-256-GCM-SIV on 16 KiB blocks, called from Blood through C. | Whether every store can have it, or only those that ask. |
