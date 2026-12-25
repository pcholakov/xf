# Static memory: a proposal

**Status: a proposal for review. Nothing here is built, and 0.0.1 does not change.** It answers one
question: can the engine take all its memory when a store opens, and never allocate after that?

Words in *italics* such as *measured*, *calculated* and *estimate* say where a figure comes from.
[DESIGN.md](DESIGN.md) explains cycles, memtables, levels and roots. All limits named here are in
[`engine/config.blood`](../engine/config.blood).

## The answer

**Yes for the work that a record causes, and no for what grows with the store.**

- **Static:** memtables, the buffers of flushes and compaction, the block cache, and the buffers of
  scans. Their sizes follow from the configuration, so they can be taken at open.
- **Not static:** the index and filter of each table, the lists of tables, and the manifest. They
  grow with the data: about 20 MiB for each GiB of entries. Reserving them means either a limit on
  the size of a store, or much memory that small stores never use. They should have one allocation
  for each table, made when the table is made, and none for each record.
- **Outside:** opening a store, exports and imports, errors, and what a caller keeps.

So the goal to adopt is: **once a store is open, applying a record allocates nothing, except where a
table is made, a set of tables changes or a root is published.** Reads allocate nothing, except for
blocks far larger than usual.

**The first reason is predictability, and the second is memory.** Two *measurements* for this
proposal:

- **A memtable's memory is not bounded in practice.** The limit of 32 MiB counts 9 bytes for each
  entry besides its key and body. The memtable takes far more. With keys of 4 bytes and no values,
  one "32 MiB" memtable took **746 MiB**. In one block of memory it takes 65 MiB.
- **One block is also faster.** With the recorded Restate workload, a write to a prototype of such a
  memtable takes half the time, and the memtable takes 36 MiB instead of 67.

**Recommendation:** build steps 1 to 4 [below](#steps), and measure after each. Steps 1 to 4 change
no stored byte. Step 5 changes the format, so it should wait until something else changes it, too.
Stop before step 6 unless stores of hundreds of GiB need it.

## What allocates today

### How often

*Measured* with `trial measure` and Blood's counter `std.perf.heap_allocs()`, with files in memory.
"Restate" is 265,840 records with 2,154,650 writes from `compare/`. "Random" is `trial workload
1024`: 511,671 records of four writes each. No helper thread was used.

| allocations | Restate | random |
|---|---|---|
| for each `apply`: mean | 25 | 17 |
| for each `apply`: half within, 99% within, most | 15, 82, 27,160 | 14, 34, 436 |
| for each write | 3.1 | 4.4 |
| for a record that ends a cycle: half within, most | 572, 1,292 | 2,100, 70,924 |
| for each `publish`: half within, most | 164, 226 | 843, 1,276 |
| for each `get`: half within, 99% within, most | | 1, 13, 21 |

The first rows leave out records that end a cycle. `trial cost` *measured* single calls: 7
allocations for a `get` from a table, 6 from the memtable, 202 for one that merges 64 operands, 24
for an `apply` of four puts, and 478 for a scan of 20,000 pairs. For one of its records, the random
workload allocated 543 MB in all, because a checkpoint does a whole cycle's work.

### What, and what bounds it

| what | where | bounded by | proposed |
|---|---|---|---|
| Key and body of each write | `Batch.record` | `record_bytes_max` | copied once, straight into the memtable's block |
| Tree nodes, a list of versions for each key, fences | `memtable.blood` | the number of writes, up to 4.2 million in a cycle | an index in the same block |
| Memtables that snapshots keep, and those being freed | `read_state.blood` | `snapshot_memory_bytes_max`, checked at the end of a cycle | a fixed number of blocks |
| Copies of entries for a flush | `job.blood`, `entry_list.blood` | 256 KiB, or all versions of one key if they are more | one buffer, and two for the entry being merged |
| Blocks read and unpacked | `run_reader.blood`, `table_files.blood` | a block: 16 KiB and one entry | two buffers for each reader |
| The block and the file being built | `block.blood`, `table.blood` | `table_bytes_max` | buffers that go from one table to the next |
| A hash for each key of a table | `table.blood` | 1.9 million for one table | the same |
| Results of merge operators | `entry.blood`, the caller's operators | the value and the operand together | the operator writes into a buffer it is given |
| Cached blocks, their names and queues | `cache.blood` | `cache_bytes_max`, plus what the allocator adds | slots of one size |
| A copy of a cached block for each reader of it | `read_state.blood` | a block for each level and scan | a buffer in the scan |
| Bounds, chunks and batches of a scan | `snapshot.blood` | what the caller asks for; the number of scans has no limit | slots for scans, with a limit |
| Results of `get` | `snapshot.blood` | one value | lent to the caller, or written to its buffer |
| Index and filter of each table | `table.blood`, `filter.blood` | the size of the store | **stays:** one allocation for each table |
| Lists of tables, plans, manifests | `plan.blood`, `manifest.blood`, `store.blood` | the number of tables | **stays:** only when tables change |

### Where the boundary is

| part | in or out |
|---|---|
| `engine/` | In, with the exceptions above. |
| `disk/` | Reads and writes are in: they must use the engine's buffers. Opening files, making paths, listing the directory and publishing are out. They happen for each table or root. |
| `embed/` | `apply`, `get`, scans and operators are in. It already gives the caller's operators a buffer to write to. |
| The Rust crate | The store's side is in. A `Transaction` is the caller's, and has its own memory. |
| The caller's operators | Out. We cannot check them, but nothing in the interface should force them to allocate. |
| Blood's runtime | Mostly in, since its counter sees what `Vec`, `Map` and strings allocate. Threads, locks and calls to the system are out. |

## The memtable

### One block

Each memtable is one block of memory. It never grows, and nothing in it is freed on its own.

- **Entries go in from the front,** in the order they are written: the LSN (8 bytes), the lengths of
  key and body with the kind (8 bytes), the key and the body. An entry never moves.
- **The index grows from the back.** It is a B+ tree of 256-byte nodes. A leaf has the positions of
  up to 61 entries, 4 bytes each, sorted by key and then by age, and links to both neighbours.
- **Emptying it resets three numbers.** So `retired`, `shrink` and their share of each record go
  away. The next memtable uses the same block.
- **It can be read in both directions,** so the fences go away, too.

Positions of 4 bytes need a memtable below 4 GiB. `Config.validate` allows more today, up to the
limit of level 1, so it would need such a limit.

*Measured* on a prototype outside the repository, against today's `Memtable`, on the devbox. Three
runs, which differed by less than 5%. Both held the same entries in the same order, compared by a
hash. A write starts from bytes that belong to someone else, as in `Batch.record`. The memory is how
much the process grew while one memtable was filled.

| | Restate | random | tiny |
|---|---|---|---|
| bytes that an entry counts for, on average | 133 | 533 | 13 |
| a write, today | 484 ns | 628 ns | 1,537 ns |
| a write, one block | 240 ns | 334 ns | 457 ns |
| allocations for each write, today | 2.3 | 3.0 | 2.1 |
| allocations for each write, one block | 0 | 0 | 0 |
| memory of one full memtable, today | 67 MiB | 54 MiB | 746 MiB |
| memory of one full memtable, one block | 36 MiB | 33 MiB | 65 MiB |
| freeing it all at once, today | 29 ms | 16 ms | 951 ms |

Today's store frees a memtable a little with each record, so nobody waits for the last row. It is
work that goes away. The prototype has no snapshots, chunks or lock, so these figures show what is
possible, and not what a store will gain. It kept entries and index in two blocks, not one.

### How large it must be

A memtable can go over its limit by one record, so it holds up to 36 MiB, as `Entry.bytes_len`
counts them. In the block, an entry takes 16 bytes besides its key and body, and up to 10 in the
index. *Calculated:* a split leaves at least 30 entries in a leaf, so leaves take at most 8.6 bytes
for each entry, and the nodes above them at most 0.6. That makes 26 bytes, where the limit counts 9.

| | block for the worst case |
|---|---|
| **A.** Count as today | 104 MiB: 4.2 million entries without key or body |
| **B.** Count what the block takes, 26 bytes | 36 MiB, always |

**A changes no stored byte, and B does.** With B, a cycle ends after fewer records, so roots differ.
Restate's cycles would have about 12% fewer writes (*calculated*), unless `memtable_bytes_max` grows
by as much. The [compaction budget](DESIGN.md) stays sufficient, since no cycle or record then has
more bytes than today. A record's own limit has to count in the same way, or one record of tiny
writes could take 12 MiB of the block. So a few records that are accepted today would be refused:
those with nearly 4 MiB of very small writes.

**Recommendation: start with A, and go to B in the next format.** Linux gives a process memory only
once it is written to. So with A, Restate's memtable still takes 36 MiB, and the other 68 MiB are
only addresses. Only a load of tiny writes takes more, and then never more than 104 MiB. B turns
36 MiB into a guarantee.

*Considered instead:*

- **A limit on writes in a cycle,** as a new field of `Config`. It changes the format as well, and
  leaves a block that is larger than what it holds.
- **A skip list.** Similar memory, and simpler. But its worst case depends on luck or on the keys,
  and we want each record to have a bound. A B+ tree has at most one split for each of its few
  levels.
- **Keep the `BTreeMap`, and put only keys and bodies in a block.** The nodes and lists of versions
  would still be allocated.
- **Many small blocks that go from a flushed memtable to the active one.** A flush is over after a
  sixteenth of the next cycle, so a store would need little more than one memtable, not two. That
  could save up to 30 MiB for each store. But an entry of up to 4 MiB must be in one piece, so space
  is lost at the end of each block, and that has to be counted the same way everywhere. It can come
  later.

### How many, and what snapshots do

**Two blocks, and `K` more for snapshots.** At the end of a cycle, the memtable before the last one
is already in tables. So one block is always free for the next cycle, unless a snapshot keeps it.

- `K` is a local option, and replaces the part of `snapshot_memory_bytes_max` that is for memtables.
  It says how many finished cycles snapshots can keep. A snapshot keeps one memtable, or two if it
  was taken before the flush was over, however long it lives.
- **If no block is free when a cycle ends, the oldest snapshots expire** until one is. They then
  fail with `SnapshotTooOld`, as they do today when they keep too much.
- **The cycle never ends later or earlier because of that,** and `apply` does not fail or wait. This
  is the rule that keeps replicas equal.
- **Recommendation: `K` = 2 in the preset,** and that is a guess to check. Today's limit of 256 MiB
  allows about seven memtables. Fewer means that many short snapshots push out a long one sooner.
  Blocks that no snapshot ever needed take addresses, but no memory.

## Flushes and compaction

One flush or job runs at a time, on the store's thread or lent to the helper. So one set of buffers
is enough. It moves to the helper with the loan, and comes back with it.

*Calculated* for the preset. "Reserved" is for the worst record: one key or value of nearly 4 MiB.
"Used" is an *estimate* for entries of about 130 bytes.

| buffers | reserved | used |
|---|---|---|
| two readers: a block as read and unpacked, and a key | 24 MiB | 64 KiB |
| the block being built, its packed form, the check, the last key | 18 MiB | 2 MiB |
| hashes of the keys of one table | 15 MiB | 1 MiB |
| the tail of one table: its index and filter | 18 MiB | 200 KiB |
| a slice of the flush, and two entries being merged | 9 MiB | 300 KiB |
| **together** | **84 MiB** | **about 4 MiB** |

**The largest record decides the first column.** With `record_bytes_max` of 1 MiB instead of 4 it
would be about half. That is a reason to ask callers for the smallest limit that they can live with.

Three things have to change for this:

- **`TableFiles.read` writes into a buffer** instead of returning a new `Vec`. Blood's
  `Fs.read_at` can already do that.
- **`Operators.apply` and `combine` write their result into a buffer.** They have a bound already:
  no result is longer than the value and operand together. The C interface works like this today.
- **All versions of one key need not fit in a slice.** Today a flush copies them together, which can
  be a whole memtable of operands for one key. It must be able to stop within a key, and carry one
  merged entry on.

## The cache

**Slots of one size, in one block of memory.** The index is a table of fixed size, and the queues of
S3-FIFO are links between slots. The policy stays.

- **Today the cache takes 23% more than its limit,** because blocks are a little larger than 16 KiB
  and jemalloc gives them 20: see
  [what the memory is](../compare/FINDINGS.md#what-the-memory-is).
- **A slot has `block_bytes_target` and a sixteenth more:** 17 KiB in the preset. A block ends after
  the entry that fills it, so most blocks with entries of up to 1 KiB fit.
- **A larger block is not cached.** Then each read of it goes to Linux. For a store with values of
  several KiB that would be most blocks, so *this is the weakest part of the proposal.* Before step
  3 is built, `compare/` has to run with such values. If it loses, the slot size becomes a local
  option.
- **In the next format, a block should end before the entry that would overfill it.** Then only an
  entry that is larger than a block makes a large block.

*Considered instead:* a ring of bytes, where a new block overwrites the oldest. It has no waste, and
takes blocks of any size. But it evicts in the order of writing, so keeping a block that is used
often means copying it.

## Reads

- **`get` writes into the caller's buffer, or lends the value to a function.** Rust already gets a
  loan. Entries are still copied under the lock, but into that buffer.
- **A scan takes a slot,** with a buffer for a block of each level and for a chunk of each memtable.
  In the preset that is about 700 KiB (*estimate*: seven runs with a block of 17 KiB as read and
  one unpacked, and two chunks of 256 KiB). `scans_max` is a local option.
- **No free slot is an error from `scan`,** and only there. It is local, like `SnapshotTooOld`. The
  same holds for `snapshot` and a limit on open snapshots. `apply` never sees either.
- **A block that does not fit is allocated,** within a local limit on such memory. Reserving 4 MiB
  for each buffer would take 56 MiB for one scan. That is the wrong price for a rare case.

## When a limit is reached

**A limit that depends on readers, the cache, the helper or other stores must never change what a
record does.** So there are only four answers:

| limit | who sees it | what happens |
|---|---|---|
| A record is too large | every replica alike | `RecordTooLarge`, before anything changes, as today |
| The memtable is full | every replica alike | The cycle ends. This depends only on the records. |
| No memtable block, because snapshots keep them | this replica's readers | The oldest snapshots expire. |
| No slot for a scan or snapshot, or no memory for a large block | the caller of that read | An error that means "try again later" |
| The cache is full | nobody | It evicts, as today. |
| A work buffer is full | | Cannot happen: its size follows from `Config`. An assertion stops the store, because that is a bug. |
| The system has no memory at open | the caller of `open` | The process ends, as today: Blood cannot report it from a `Vec`. |

The last row is an advantage only in part. A store that has opened no longer fails for lack of
*addresses*. But Linux can still run out of memory when a reserved page is first written to. To rule
that out, a store would have to write to every page at open, which should be an option, and not the
default: [the next section](#how-much-memory) shows what it costs.

## How much memory

*Calculated* for one store with the preset, except where a measurement is named. "In use" is with a
load like Restate's. "Today" is from
[FINDINGS.md](../compare/FINDINGS.md#what-the-memory-is), in MB of 1,000,000 bytes, like the rest of
this table.

| MB | today, in use | proposed, in use | proposed, reserved with A | reserved with B |
|---|---|---|---|---|
| two memtables | 58 | 75 | 218 | 75 |
| `K` = 2 for snapshots | | 0 to 75 | 218 | 75 |
| cache | 83 | 72 | 72 | 72 |
| buffers for work | in the next row | 4 | 88 | 88 |
| 16 scans | in the next row | up to 12 | 12 | 12 |
| tables, manifests, and the driver's 7 | 47 | about 43 | as needed | as needed |
| held by the allocator, unused | 61 | about 10 | | |
| **one store** | **249** | **about 205 to 290** | **608** and tables | **322** and tables |
| **24 stores** | **6,400** at most | **about 4,900 to 7,000** | 14,600 and tables | 7,700 and tables |

What this says:

- **It saves about a fifth without snapshots, not half.** What is saved is mostly what the allocator
  holds. That row is an *estimate*, and the one that matters most.
- **Two memtables take more than now, most of the time.** Today the second one is freed during the
  next cycle. A block that has been used once stays in memory.
- **With long snapshots it can take more than now.** A block for a snapshot stays in memory after
  the snapshot is gone.
- **RocksDB takes 2.9 to 3.1 GiB for 24 stores.** This proposal does not close that gap. Sharing the
  cache would, together with it: see
  [the targets after 0.0.1](DESIGN.md). Slots of one size make sharing simpler.
- **Many small or quiet stores lose.** A store that is never written to takes hardly anything,
  because its pages are never touched. But one that was busy once keeps its blocks: up to 75 MB for
  memtables, where today it keeps what the active one holds. Thousands of stores need a smaller
  `memtable_bytes_max`, as [TENANTS.md](TENANTS.md) already says for other reasons, or spare blocks
  that stores share.

**Sharing spare blocks between stores** would save most: 24 stores need 24 active memtables, but
rarely more than a few others. But then a store can find no spare block when its cycle ends. It may
not end the cycle elsewhere, so it has to wait for another store's flush, and that store may have no
records coming in. A safe version keeps two blocks for each store, and shares only those for
snapshots. *Not proposed now.*

## Speed and bytes written

*Expected, to be measured:*

- **Bytes written stay the same** in steps 1 to 4, and every root with them. That is also the test:
  the golden stores and the simulator's roots must not change.
- **`apply` gets faster.** Of 484 ns for a write to the memtable, the prototype saves about half. A
  record of eight writes would save 2 µs. What share that is of a whole workload, only `compare/`
  can say.
- **The longest pauses should hardly change.** They come from compaction and from files.
- **On EBS, memory is speed:** 24 stores apply 91,000 records a second with 24 GiB, and 133,000 with
  64. Each GiB saved goes to Linux's cache of files.
- **B writes slightly more,** because cycles are shorter, unless `memtable_bytes_max` grows with it.

**How each step is measured:** `rust/examples/cost.rs` and `trial cost` for single calls, `trial
measure` for the longest calls and memory, and `compare/` with one store and with 24, on NVMe and on
EBS. A step that makes `compare/` more than 2% slower, or takes more memory with 24 stores, is not
merged without a decision.

## What Blood can and cannot do

Checked with Blood 0.0.22:

| | |
|---|---|
| **No allocator can be passed** to `Vec`, `Map` or anything else. | So one block means one `Vec<u8>`, and positions in it instead of references. The prototype does this without unsafe code. |
| **`provide { std.mem.Arena }` does not help.** | What is allocated in it must not leave the block, and a memtable outlives each call. |
| **A full `Vec` grows without a word.** A `Vec` made for 100 bytes got 256 after 200 pushes. | A small type of our own wraps it, with a limit that it checks. `Vec.try_push` does not grow, but the real capacity depends on the allocator, so our type has to compare with its own limit. |
| **`Map` allocates even when its size stays the same.** After `with_capacity(4096)`, 100,000 replacements made 3 allocations. `VecDeque` made none. | The cache needs a table of its own. |
| **Memory cannot be given back to Linux in part.** We found no call for it. | A block that was used stays in memory until the store closes. |
| **`heap_allocs()` counts for one thread.** | The check has to run on the helper's thread as well. |
| **`@budget(max_heap_allocs: 0)` traps at the allocation.** | It shows the line that broke the rule. |

## How to show that nothing allocates

1. **In every simulated run.** The test harness reads `heap_allocs()` around each call. After open,
   `apply`, `Loan.advance`, `get` and a scan's `visit` must add nothing. The exceptions are counted
   by name: a table made, a set of tables changed, a manifest encoded. The seeds must include the
   largest record, tiny writes, one key with only operands, and more snapshots than `K`.
2. **`@budget(max_heap_allocs: 0)`** on wrappers in
   [`allocation_tests.blood`](../engine/tests/allocation_tests.blood), which today allow 8
   allocations for a small record. They name the line when the first check fails.
3. **A list of functions that may allocate,** checked by the gate. `blood profile --alloc` prints
   each function of the program that has a call to the allocator. The gate would compare that with a
   file, and refuse new names. This also covers code that no test reaches.
4. **The sizes are asserted at open,** from `Config`, and a test fills each buffer to its limit.
5. **A planted bug:** one `Vec.push` past the limit has to be caught, as with the gate's other
   [mutants](TOOLCHAIN.md).

The first check is a test and not a proof. The third is close to one for the engine, but says only
that a function can allocate, and not when.

## Steps

Each is useful by itself, and can be the last.

| | step | changes roots | what it gives |
|---|---|---|---|
| 1 | **Count.** Add check 1 with today's numbers as limits, which may only fall. | no | No later change can add allocations unseen. |
| 2 | **The memtable in one block,** counted as today (A), with `K` blocks for snapshots. | no | A real bound on memory, faster writes, and an end to freeing by parts. The largest gain. |
| 3 | **Cache slots.** | no | The limit is what the cache takes. |
| 4 | **Buffers for work and reads,** and new signatures for `TableFiles`, `Operators`, `get` and `scan`. | no | `apply` allocates only where tables change. |
| 5 | **The next format:** count 26 bytes (B), and end blocks before they overflow. | **yes** | 36 MiB is a guarantee, and hardly any block misses the cache. |
| 6 | **Read the index through the cache.** | perhaps | Memory no longer grows with the store. A read can then need two blocks from the disk. |

**Step 5 needs a point in the log** at which all replicas switch, or new stores, as
[STYLE.md](STYLE.md) asks of each change to stored bytes.

**Where to stop:** after step 4, and after 5 once there is another reason to change the format. Step
6 is a different trade, for very large stores, and deserves its own design.

**When to give up:** if step 2 does not make `compare/` faster or smaller with 24 stores, the bound
on memory is still worth it. If step 3 or 4 does not either, leave it out.

## Questions for reviewers

1. Is "nothing for each record, one allocation for each table" the right line? Or should a store
   have a stated maximum size, and reserve all of it?
2. Does expiring the oldest snapshots hold for all callers when `K` is small?
3. Is A acceptable as an interim step, when it only reserves addresses, and Linux may refuse the
   memory later?
4. Is there a way for a memtable block to be missing at the end of a cycle that is not a snapshot?
