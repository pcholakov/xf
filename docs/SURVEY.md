# Architectural Fit Across Log-Backed Systems

Background research note (2026-12-25) comparing `xf`'s storage contract against twelve public
log-backed databases and state machines. See [DESIGN.md](DESIGN.md) for the design note.

We used a workload modeled on Restate's partition store as our first reference benchmark, so we
checked `xf`'s assumptions against other systems that apply an ordered log to a local store. All
findings below come from public documentation, papers, and source code; we ran none of these
systems, and none of these projects has adopted or endorsed `xf`.

Statements with a link come from the cited source. Paragraphs marked *Inferred* are our own analysis.

## In short

- **The core contract is general.** Several systems pair one ordered log with one local store, turn
  off the store's own write-ahead log, and replay after a crash. That is `xf`'s contract.
- **Comparing replicas in O(1) is the clearest differentiator.** At least four systems below built
  separate checksum or hashing mechanisms to detect divergent replicas. In `xf`, the root hash does
  this by construction.
- **Strongest structural fits:** Single-log-per-store replicated state machines (Delos, YugabyteDB
  tablets, partitioned TiKV regions, and on-disk state machines for Raft libraries such as
  Dragonboat).
- **Clear non-fits:** Multi-log shared-store layouts (CockroachDB, default TiKV), historical
  time-travel page servers (Neon), and non-replicated local state (Flink).
- **Three assumptions narrowed our early design:** applying only committed records (no undo),
  stateless compaction filters without a log-driven time cutoff, and no range splits or range
  deletes.
- **Encryption belongs mainly above the store** (or on an encrypted volume), though `xf` should not
  rule out table-level encryption at rest later.

## The systems

| system | log and store | fit |
|---|---|---|
| [Delos][delos21], Meta's control plane databases | One shared log. Each server applies it to its own RocksDB, on one thread, and flushes in the background. | good |
| [YugabyteDB][yb-perf] | A Raft log and a RocksDB for each tablet. RocksDB's log is off. | good, if tablets can split |
| [TiKV, partitioned][tikv-prk] | A RocksDB for each region, [written without its log][tikv-wal]. | good, if regions can split |
| [Dragonboat][dragonboat], a Raft library | The user brings a state machine on disk. It must be deterministic, and says which index it has kept. | good |
| [etcd][etcd-files] | A Raft log, applied to one B+tree that also keeps old revisions. | good for the contract; the data is small |
| [Zeebe][zeebe-plan], Camunda's workflow engine | A Raft log and a RocksDB for each partition. [RocksDB's log is off][zeebe-wal]. | needs undo |
| [Kafka Streams][ks-mem] | A changelog topic for each RocksDB, whose own log is off. | needs undo |
| [FoundationDB][fdb-path] | Each storage server pulls its part of the log in order. | needs undo and range deletes |
| [CockroachDB][crdb-log], and [TiKV by default][tikv-one] | Many Raft logs share one store. | poor |
| [Flink][flink-wal] | RocksDB without its log. State is restored from checkpoints, and there are no replicas to compare. | poor |
| [Neon's pageserver][neon] | Applies Postgres's log to layers that keep history, and reads pages as of an old LSN. | poor |
| [TigerBeetle][tb] | One log, and an LSM tree that is identical on every replica. | has its own, and is where some of our ideas come from |

## What they need

### Sizes

| system | one write | one store |
|---|---|---|
| `xf`, preset | record: 4 MiB | planned for up to about 585 GiB |
| Delos, [one typical deployment][delos20] | median 500 bytes, at most 150 KB | 1 to 10 GB |
| etcd | [request: 1.5 MiB][etcd-limits] | 2 GiB, at most 8 GiB suggested |
| Zeebe | [message: 4 MB][zeebe-cfg] | [around 2 GB][zeebe-plan] under heavy load |
| TiKV | [log entry: 8 MiB][tikv-cfg] | region: 256 MiB; [10 GB][tikv-split] with a store for each |
| FoundationDB | [transaction: 10 MB; value: 100 kB; key: 10 kB][fdb-limits] | |
| CockroachDB | [Raft command: 64 MiB, and never set below 4 MiB][crdb-cmd] | [range: 512 MiB][crdb-zones] |
| YugabyteDB | *not looked up* | [tablet: 10 GB, hundreds on a node][yb-size] |

Limits are defaults, and may be changed.

*Inferred:*

- **The preset's record limit fits the coordination systems and not the databases.** It is a
  setting, `Config.record_bytes_max`, so this is about the preset and its cost, and not about the
  format.
- **Values have a lower limit than batches** in FoundationDB, by a factor of 100. That is an
  argument for a separate limit on entries: see [question 1](DESIGN.md#open-questions).
- **Large values are common enough to matter.** New TiKV clusters keep values [from 32
  KiB][tikv-cfg] outside the tree, and CockroachDB [can do so too][crdb-storage]. For `xf` this
  [stays on paper](TENANTS.md#large-values) until a user has such values.

### State that is ahead of the committed log

`xf` applies only committed records, and cannot undo one. Three systems do not work that way:

- **Zeebe** [processes records that are not committed yet][zeebe-ahead]. It holds back side effects
  and snapshots until they are.
- **Kafka Streams** writes to its store before the changelog commits. With exactly-once processing
  it [wipes the store after an error][ks-upgrade]. Since 4.4 it can instead buffer writes until the
  commit, [64 MB by default][kip892]. That is off unless asked for.
- **FoundationDB** [keeps the last 5 seconds in memory][fdb-path], because its storage servers may
  have to roll back.

*Inferred:* all three solutions put the part that may be undone in memory, above the files.
[`Transaction`](DESIGN.md#transactions) is such a buffer, and reads see through it. But `commit`
takes all of its records, and cannot leave some for later. A system whose log commits steadily needs
to apply the oldest records of the buffer and keep the rest.

### Garbage that depends on time

- **Flink's** filter for expired state [compares with a clock][flink-ttl].
- **TiKV's** filter drops versions [older than a safe point][tikv-gc] that each node holds in
  memory.
- **etcd** sends [compaction through its Raft log][etcd-compact], so that members agree on it.

*Inferred:* `xf`'s `keep` sees a key and a value, and nothing else. A filter that used a clock would
give replicas different roots. The deterministic answer is etcd's: the log carries the cutoff
watermark. Reads apply the filter too, so each snapshot keeps the cutoff that held when it was
taken.

This would serve expiry, but not all old versions. An old version may go only if a newer one exists,
and `keep` sees one entry at a time.

### Deleting and splitting ranges

- **FoundationDB** has [clearing a range][fdb-clear] in its interface. Kafka Streams [deletes
  ranges][ks-range] in its stores.
- **YugabyteDB** splits a tablet [with hard links to the same files][yb-split] and bounds on the
  keys. Later compaction removes the rest. TiKV and CockroachDB split their ranges as well.

*Inferred:* the caller can always scan and delete, but in a system that drops tables, that costs a
log record for each slice. For splitting, [cutting a range out of a
root](TENANTS.md#what-happens-to-each-table) is already worked out. It keeps most files, rewrites at
most two tables of each level, and gives every replica the same root. We planned it for restoring a
tenant, but splitting a shard is the more common use.

### Many stores on one machine

- **Memory is shared wherever each shard has a store.** YugabyteDB has [one limit for all
  memtables][yb-perf], and Flink [one for each slot][flink-mem]. Zeebe [offers a budget for each
  partition or for the broker][zeebe-cfg], and Kafka Streams [shows how to share one][ks-mem].
- **YugabyteDB then flushes the memtable with the oldest record.**

*Inferred:* this supports the [first target after 0.0.1](DESIGN.md#speed), and its caution. A flush
that depends on a node's other stores is what `xf` cannot do, because replicas would end cycles at
different records.

CockroachDB recommends [up to 10 TiB for a node][crdb-prod]. That is about 20,000 full ranges, so
`xf` with a store for each range is out of the question. Several logs in one store would give up
equal roots, because nodes hold different sets of ranges.

### Reads

- **Every scan in Zeebe is over a prefix,** [says its code][zeebe-prefix], which gives RocksDB a
  prefix of 8 bytes for its filters.
- **CockroachDB orders keys with [a function of its own][crdb-cmp].** `xf` orders them by their
  bytes.
- **Neon and etcd read old versions,** Neon by LSN and etcd by revision.

*Inferred:* prefix Bloom filters would help many log-backed workloads, not just one reference
workload, if they are ever added; any prefix rule would belong in the store configuration. Old
versions belong in the keys, as in etcd. A snapshot in `xf` serves one long read, not historical
time travel.

### Snapshots and quiet logs

- **Delos** takes a snapshot [every 10 minutes][delos20], and **Zeebe** [every 5][zeebe-plan].
- **Kafka Streams** warns that [a store with few writes may not flush][ks-mem] until it is closed.

*Inferred:* the last point is why `xf` has checkpoint records. Early checkpoints [write a lot
more](DESIGN.md#pauses), but we found no system above that clearly needs them more often than a
cycle. At Delos's 150 writes a second of 500 bytes, the preset's cycle takes about 7 minutes. So the
cheaper checkpoint that DESIGN.md describes can keep waiting for a caller.

### Finding replicas that differ

- **CockroachDB** compares checksums of each range [every 24 hours][crdb-check], at a limited rate.
- **etcd** [compares hashes between members][etcd-hash]. Version 3.5 had [a bug that made them
  differ][etcd-bug], and the write-up lists cases that its check misses.
- **Delos** keeps [incremental checksums][delos21] of its store for this.
- **TigerBeetle** [stops a replica][tb-sync] whose checkpoint differs.

*Inferred:* this is the strongest reason for others to look at `xf`. The comparison costs one hash
for each root, and covers the files as well as the contents. The price is that all replicas must run
the same configuration and operators, and no write may bypass the log.

### Encryption

- **YugabyteDB, TiKV and CockroachDB encrypt files in or below the store,** with data keys that the
  database makes and a key above them that the user controls ([1][yb-ear], [2][tikv-ear],
  [3][crdb-ear]). YugabyteDB has a new data key for each file.
- **FoundationDB** [removed its experimental encryption at rest][fdb-ear] in 8.0.

*Inferred:* there are two needs, and they belong in different places.

1. **Making one tenant's data unreadable** belongs above `xf`, which stores what the caller has
   sealed: see [TENANTS.md](TENANTS.md#encryption).
2. **Files that are useless without a key** can be had from an encrypted disk. A host that has to do
   it itself could seal tables below the engine, in [`TableFiles`](DESIGN.md#two-packages). The
   engine names and checks the bytes before they are sealed, so each replica could have keys of its
   own, and roots would still be equal. But whoever stores such files could no longer check them
   against their names without the key. And manifests, which hold some of the caller's keys, do not
   go through that service.

So `xf` needs no keys. The second way would need a change to `xf.disk`, and can wait for a caller
that cannot encrypt its disk.

## What we propose

In order of how many of these systems it would help for its cost:

| | change | who has this need | when |
|---|---|---|---|
| 1 | **A watermark that the filter can read, raised by a log record** and kept in the manifest, such as a cutoff for expiry | Flink; TiKV in part | **undecided** until a caller has a real use for it. The [specification](DESIGN.md#a-watermark-for-the-filter) is on paper. |
| 2 | **Commit the oldest records of a transaction** and keep the rest | Zeebe, Kafka Streams, FoundationDB | **parked** until a caller needs it. It is only in the Rust binding, and changes no stored bytes. |
| 3 | **Cut a root by key range,** for splitting a shard as well as for restoring a tenant | YugabyteDB, TiKV | **parked** until a caller splits shards. The design is on paper. |
| 4 | **A limit for entries, apart from the one for records** | FoundationDB | with question 1 in DESIGN.md |
| 5 | **The prefix for filters as part of the configuration,** and not a rule for one caller's keys | Zeebe | open; not currently planned |
| 6 | **Range deletes** in the engine | FoundationDB, Kafka Streams | open. Scanning and deleting works until a user shows that it costs too much. |

**What should stay as it is:**

- **One log for each store, and no log in `xf`.** This rules out CockroachDB's layout, but equal
  roots and the simple recovery depend on it.
- **No undo in the engine.** A buffer above it is enough, and is what the others do.
- **No reads of the past, and no custom order of keys.** Both can be had by how keys are written.

## What this survey does not show

- **We chose the systems,** and looked for ones with a log. It is not a sample of all databases.
- **Most sizes are limits or defaults.** Only Delos's write sizes were measured in production. How
  large typical writes are elsewhere, we do not know.
- **"Good" means that the contract fits.** It says nothing about speed, and `xf` is an experiment.

[crdb-check]: https://github.com/cockroachdb/cockroach/blob/master/pkg/kv/kvserver/consistency_queue.go
[crdb-cmd]: https://github.com/cockroachdb/cockroach/blob/master/pkg/kv/kvserver/kvserverbase/base.go
[crdb-cmp]: https://github.com/cockroachdb/cockroach/blob/master/pkg/storage/pebble.go
[crdb-ear]: https://www.cockroachlabs.com/docs/stable/encryption
[crdb-log]: https://github.com/cockroachdb/cockroach/blob/master/pkg/kv/kvserver/logstore/logstore.go
[crdb-prod]: https://www.cockroachlabs.com/docs/v25.4/recommended-production-settings
[crdb-storage]: https://www.cockroachlabs.com/docs/stable/architecture/storage-layer
[crdb-zones]: https://www.cockroachlabs.com/docs/stable/configure-replication-zones
[delos20]: https://www.usenix.org/system/files/osdi20-balakrishnan.pdf
[delos21]: https://maheshba.bitbucket.io/papers/delos-sosp2021.pdf
[dragonboat]: https://github.com/lni/dragonboat/blob/master/statemachine/disk.go
[etcd-bug]: https://github.com/etcd-io/etcd/blob/main/Documentation/postmortems/v3.5-data-inconsistency.md
[etcd-compact]: https://github.com/etcd-io/etcd/blob/main/api/etcdserverpb/raft_internal.proto
[etcd-files]: https://etcd.io/docs/v3.6/learning/persistent-storage-files/
[etcd-hash]: https://etcd.io/docs/v3.7/op-guide/data_corruption/
[etcd-limits]: https://etcd.io/docs/v3.7/dev-guide/limit/
[fdb-clear]: https://apple.github.io/foundationdb/api-python.html
[fdb-ear]: https://github.com/apple/foundationdb/pull/12667
[fdb-limits]: https://apple.github.io/foundationdb/known-limitations.html
[fdb-path]: https://apple.github.io/foundationdb/read-write-path.html
[flink-mem]: https://nightlies.apache.org/flink/flink-docs-stable/docs/ops/state/state_backends/
[flink-ttl]: https://flink.apache.org/2019/05/17/state-ttl-in-flink-1.8.0-how-to-automatically-cleanup-application-state-in-apache-flink/
[flink-wal]: https://github.com/apache/flink/blob/master/flink-state-backends/flink-statebackend-rocksdb/src/main/java/org/apache/flink/state/rocksdb/RocksDBResourceContainer.java
[kip892]: https://cwiki.apache.org/confluence/display/KAFKA/KIP-892%3A+Transactional+Semantics+for+StateStores
[ks-mem]: https://kafka.apache.org/44/streams/developer-guide/memory-mgmt
[ks-range]: https://github.com/apache/kafka/blob/trunk/streams/src/main/java/org/apache/kafka/streams/state/internals/RocksDBStore.java
[ks-upgrade]: https://kafka.apache.org/44/streams/upgrade-guide
[neon]: https://github.com/neondatabase/neon/blob/main/docs/pageserver-compaction.md
[tb]: https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/ARCHITECTURE.md
[tb-sync]: https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/internals/sync.md
[tikv-cfg]: https://docs.pingcap.com/tidb/stable/tikv-configuration-file
[tikv-ear]: https://docs.pingcap.com/tidb/stable/encryption-at-rest
[tikv-gc]: https://github.com/tikv/tikv/blob/master/src/server/gc_worker/compaction_filter.rs
[tikv-one]: https://docs.pingcap.com/tidb/stable/tikv-overview
[tikv-prk]: https://docs.pingcap.com/tidb/stable/partitioned-raft-kv
[tikv-split]: https://github.com/tikv/tikv/blob/master/components/raftstore/src/coprocessor/config.rs
[tikv-wal]: https://github.com/tikv/tikv/blob/master/components/raftstore-v2/src/operation/command/mod.rs
[yb-ear]: https://github.com/yugabyte/yugabyte-db/blob/master/architecture/design/docdb-encryption-at-rest.md
[yb-perf]: https://docs.yugabyte.com/stable/architecture/docdb/performance/
[yb-size]: https://www.yugabyte.com/blog/rocksdb-scaling-limitation-have-an-impact-on-yugabytedb/
[yb-split]: https://github.com/yugabyte/yugabyte-db/blob/master/architecture/design/docdb-automatic-tablet-splitting.md
[zeebe-ahead]: https://github.com/camunda/camunda/blob/main/zeebe/stream-platform/src/main/java/io/camunda/zeebe/stream/impl/SideEffectRunner.java
[zeebe-cfg]: https://docs.camunda.io/docs/self-managed/components/orchestration-cluster/zeebe/configuration/broker-config
[zeebe-plan]: https://docs.camunda.io/docs/self-managed/components/orchestration-cluster/zeebe/operations/resource-planning
[zeebe-prefix]: https://github.com/camunda/camunda/blob/main/zeebe/zb-db/src/main/java/io/camunda/zeebe/db/impl/rocksdb/ZeebeRocksDbFactory.java
[zeebe-wal]: https://github.com/camunda/camunda/blob/main/zeebe/zb-db/src/main/java/io/camunda/zeebe/db/impl/rocksdb/RocksDbConfiguration.java
