# Tenants and large values

Status: direction of 2026-12-24. Nothing here needs a change to the engine now. Restoring [one
tenant out of a snapshot](#restoring-one-tenant-out-of-a-snapshot) is worked out on paper, and not
built. [DESIGN.md](DESIGN.md) is the design note, and its milestones say when each part comes.

## One partition for each tenant

A tenant that has to move on its own gets **a partition of its own**. A partition has one store, as
now. To move the tenant to another cluster, Restate moves that store whole, with the
[export and import](DESIGN.md#exports) that exist, and moves the tenant's identity with it.

1. **Export while the partition runs,** as often as wanted. Each export copies only the tables that
   the one before does not name.
2. **Stop the partition** with a checkpoint record. Its root then covers every record. The old
   cluster applies nothing after it, or there would be two tenants.
3. **Export that root.** Only this copy and the import make the tenant wait.
4. **Import it in the new cluster,** by the root that the old one names. Every byte is checked
   against it.
5. **Go on with a log whose next record comes after the root's LSN.** Then the old store can go.

This gives us more than a common store would: tenants do not share a cycle, a cache or a file, a
tenant is dropped by deleting a directory, and rows that belong to a partition, such as the outbox,
belong to the tenant.

**What `xf` still lacks for this:**

- **Limits for many small stores.** With `Config.small_partition`, a store can hold up to two
  memtables of 32 MiB and a cache of 64 MiB. With 1,000 partitions, a node may have hundreds of
  stores. Smaller limits help a lot: 60 stores with limits that fit their data [needed 45 MiB
  more][tenants] than one store, and 200 needed 140 MiB more. A
  cache that all stores of a process share would help too. Blocks go by their hash, so it is safe,
  and the branch below has it.
- **Partitions that go quiet.** They do no work, but keep a memtable that is partly full, and the
  log since the last root. Restate can send a checkpoint record.

**What Restate has to change,** from reading its code at `4db7345de`:

- **A tenant has to get a partition.** Partitions are ranges of hashed keys today. So the data of a
  tenant is spread over all of them, unless all of it is in one scope. The default is 24
  partitions, and 65,535 are allowed.
- **Keys that hold the partition's number:** the outbox, timers, deduplication and the state
  machine's own rows. The new cluster has to use the same number, or the keys have to do without.
- **A log that starts late.** Restate can make a log whose first LSN is not the oldest one. Whether
  it can do so for a partition that moves in has not been checked.
- **Snapshots of another cluster** are refused today, by name and by fingerprint.
- **What is not in the store:** deployments and services are the cluster's metadata.

### Set aside: a store for each tenant inside a partition

The first plan was a group of stores in each partition, with one cycle and one root. We built and
measured a prototype. With 60 tenants, one recorded load and one cycle for all of them:

| | NVMe: records a second | longest wait, at a steady 1,000 a second | EBS: records a second | longest wait, at a steady 1,000 a second |
|---|---|---|---|---|
| one store | 16,545 | 6.0 ms | 8,539 | 25 ms |
| 60 stores, one cycle | 16,073 | 6.3 ms | 6,603 | 20 ms |
| 60 stores, each with its own pace | | | 6,073 | 1,791 ms |

It works, but we do not need it:

- **It solved a problem that partitions already solve.** Partitions have logs of their own, so their
  stores never have to end a cycle at the same record.
- **It would cost a lot more.** Creating, moving, splitting and dropping a store inside a group each
  need rules of their own for crashes, and a model. The prototype has none of them.
- **Its size was wrong.** We expected 1,000 tenants to be about 40 in each of 24 partitions. But a
  tenant is spread over all partitions, unless it has a scope.

The branch [`tenant-groups`](https://github.com/pcholakov/xf/tree/tenant-groups) has the design, the
prototype and all measurements. Reconsider it if many small tenants must share a partition and still
move on their own.

Neon, an outside reviewer, reported these problems in the prototype. We have not checked them, and
whoever picks the branch up should do so first:

- `disk/group.blood:69` writes the manifest on open without `reserve` or `write_manifest_again`,
  which breaks rule 10 of [FAULTS.md](FAULTS.md) on a full disk.
- `disk/group.blood:160` and `206-216` stop the group when a leftover cannot be deleted, which
  breaks rule 1.
- `decode` in `disk/group.blood:134-139` accepts any byte for `is_resting`, and does not validate
  `level_1_goal`.
- `group.blood:229` changes state before it validates the indices of members.

## Restoring one tenant out of a snapshot

Status: worked out, **not built**. It matters only if tenants share a partition. Then one of them
may have to be restored, or moved, without the others.

**The result is a new store** that holds the keys of one range, such as all keys with one prefix. It
cannot go into a store that has data: that would be a write that is not in the log.

### What happens to each table

Every run, that is the flush and each level, is sorted and its tables do not overlap. The manifest
has the first and last key of each. So for each table of the snapshot:

| the table | what happens |
|---|---|
| has no key in the range | It is left out, and not even read. |
| has only keys in the range | **The same file, with the same name.** It is copied and checked as in an import. |
| crosses an end of the range | It is **cut**: the blocks in the range are read, and their entries go to one new table in the same place. Values, deletes and operands stay what they are, and nothing is merged. |

**At most two tables of each run are cut,** one at each end. With five levels and a flush, that is
12 tables of about 8 MiB, however large the store or the tenant is.

*Computed* from the manifest and the indexes of one real store, with 883 MiB of files from the
recorded load. The range is a share of the store at 20 places. Figures are means, and the most in
brackets:

| share of the store | tables kept as they are | tables that are cut | read from those |
|---|---|---|---|
| 1/200: 4 MiB | 0.1 | 4.7 (6) | 4.3 MiB (4.4) |
| 1/60: 14 MiB | 2.1 | 5.2 (7) | 6.2 MiB (11) |
| 1/10: 87 MiB | 19 | 6.1 (7) | 11 MiB (14) |
| 1/2: 434 MiB | 108 | 6.9 (8) | 14 MiB (21) |

**Why the result is a valid store.** A table is replaced by at most one, which has no more entries
or bytes. So each level stays sorted and within its limits, and the deepest one still has only
values. For each key in the range, a read finds the same entries in the same order. A test would
have to show that compaction starts well from any such cut.

*Considered instead:*

- **Keep the whole file, and put bounds in the manifest.** Nothing is rewritten, but the file still
  holds other tenants' data. Every read, scan and job would have to respect the bounds, and the
  format would change.
- **Import the whole snapshot, scan the range, and write it to the new store as records.** This
  works with what we have. It copies the whole store, and writes the tenant's data again. It is also
  the way into a partition that already has data.

### How it is checked

**Every byte that is used is checked against the old root,** without reading the rest: the root is
the hash of the manifest, the manifest names each table by the hash of its tail, and the tail has
the hash and the bounds of every block. So it also shows that nothing in the range was left out.

**The result has a root of its own.** It depends only on the old root, the range and the version of
the format. Replicas that restore the same range on their own get the same root, and can compare it.

**But the new root does not say where it came from.** So the first record of the new log should have
the old root, the range and the new root. Anyone who has the snapshot can then repeat the cut. That
reads only the tables that were cut, because the others have the same names in both manifests.

### What it needs from Restate

**A tenant's prefix in front of every key.** Today, keys start with their kind and then have the
partition key, so a tenant is one range for each kind, and more:

- Outbox and timer rows start with the partition's number, and blobs and secondary indexes have a
  time before the partition key. Statistics are sums over all tenants. None of these can be cut out
  by a range.
- For the other kinds, a sixtieth of that store is in 27 tables that have to be cut, not 5, and
  hardly any table is kept whole.

The prefix has a price. A partition reads its timers and its outbox in order, over all tenants. With
a prefix, that is one scan for each tenant. It should add little to the size of tables, because keys
share prefixes within a block, but that is not measured.

### How large the change is

*Estimated:*

| part | lines |
|---|---|
| Cut a table, and cut a manifest: a pure function over runs, with the readers and builders we have | 100 |
| A range for `Store.import`. The order of its writes does not change. | 50 |
| Tests: random stores and ranges against a sorted map, compaction afterwards, faults and crashes, and planted bugs | 300 |
| The binding for Rust, beyond that for whole exports | 30 |

The format of tables and manifests stays as it is, and so do `plan`, compaction and reads. So
nothing that exists has to change its root, and waiting makes it no harder.

**Recommendation: build it when Restate puts tenants that must be restored alone into one
partition,** and decides on the prefix. While each has its own partition, a whole import does it.

## Encryption

**Encryption should be possible, and is mainly the job of the layers above `xf`.** The caller's log
holds the same data as the store, and so do its snapshots and backups. If only `xf` encrypted,
destroying a key would erase nothing until the log is trimmed. The caller also knows whose data a
value is, and which key belongs to it.

So the caller seals a value before it enters the log. Every replica then stores the same sealed
bytes, equal roots cost nothing extra, and `xf` needs no keys. For a disk that is lost or stolen,
encryption by the disk or the file system is enough.

What `xf` does to keep this easy:

- **It treats values as bytes.** Operators and filters should need only a small header, and never
  the sealed part.
- **It can still compress keys and metadata,** a block at a time. Sealed bytes do not compress, so
  the caller compresses a value before sealing it.
- **It names files by the hash of their bytes.** Should `xf` ever seal its own files, for keys and
  other metadata, a replica or object storage could still check them without a key. Sealing would
  have to give equal bytes on every replica, so the usual random salt for each file, as in
  SurrealKV, would not do.
- **A tenant that has its own partition has its own store,** so its files hold nobody else's data.

Keys stay readable to `xf`, because it sorts by them. A caller that cannot accept that has to encode
them in a way that keeps the order it needs.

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

## What we looked at in other systems

Read in their code and documents on 2026-12-24.

- **SurrealKV 1.4.0** has one active key for a whole database, and a random salt for each file.
- **Egres** has a tree for each table and index, and a tenant is a database. A tree splits in place,
  and both sides name the same files. Its page describes caps on each tenant's CPU, memory and I/O,
  but its documents say that enforcing them is still to come.

With a partition for each tenant, they share a machine and nothing else. So limits for each belong
in Restate, before the log.

[tenants]: https://github.com/pcholakov/xf/tree/bench-results/compare/results/8e5b59c/tenants-nvme
