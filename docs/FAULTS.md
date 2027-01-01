# Storage faults: what `xf` promises, and against what

This is the contract for files on disk. `disk/store.blood`, `disk/open.blood`,
`disk/directory.blood`, `disk/turn.blood` and `disk/export.blood` carry it out. A change to
publishing, recovery, exports or file handling must keep this file true.

## The promise

1. **Applied is not durable.** `apply` returns before anything reaches the disk. The external log
   holds the only durable copy of a record until a published root covers it.
2. **`lsn_durable` is a promise.** Once the store reports it, every record up to it survives a crash
   or power loss, provided the disk keeps what it said it had synced.
3. **The store opens at a root it published, or it refuses to open.** It never opens on part of a
   root.
4. **The store never returns bytes that fail their hash.** It reports corruption instead.
5. **The store never hides a gap.** If the records between its root and the caller's log are gone, it
   refuses to open.

Losing applied records in a crash is normal: the caller replays them from the log. If a disk breaks
its own promise, the store may become unavailable. It must not become wrong.

## Rules

Each rule prevents a specific failure. "Model" means a planted bug in
`engine/tests/publish_order_tests.blood` breaks the rule, and the model catches it.

1. **Publish in this order:** write the tables, sync them, sync their directory; write the manifest
   to a temporary name, sync it; rename it; sync the directory; only then report `lsn_durable`, and
   only after that delete tables the new root does not need. When creating a store, also sync the
   directory that contains it.
   Tables may be written and synced long before the root that names them, since nothing reads them
   after a crash. The store writes a table in pieces to one open file `new`, syncs the file once
   before closing it, and gives the table its name once it is whole. Tables that nothing needs any
   more are queued when a root is published. The next loan deletes those that are queued, after it
   has published its root. The store also deletes one with each record, if no other thread is
   changing files. Both check again first that nothing needs the file. The rest go with the next
   root, or when the caller asks to publish and the newest root is durable already, but never while
   another thread is changing files. A table that a snapshot held when the root was published is not
   queued. It waits for the next published root, even if the snapshot is released before. A failed
   delete does not stop the store. The file is a leftover, and is tried again.
   (Model: `rename_unsynced`, `rename_early`, `report_early`, `skip_table_name`.)
2. **Never sync the same data again after a failed sync.** Linux marks the data clean after the
   failure, so the second sync succeeds without writing it. Stop the store, reopen it and replay.
   (Model: `retry_sync`.)
   With a helper thread, only one thread at a time makes, writes, syncs, renames or deletes files, and
   after a failure none does any more, except that a failed delete stops nothing. So a sync never
   covers for one that failed on the other thread. The thread that applies records learns of the
   failure when it next publishes, or takes the work back. Until then it only applies records in
   memory, which promises nothing (promise 1).
   Blood checks this when it compiles: each function that changes the files of a store asks for a
   `DiskPermit`. Whoever makes or opens a store has one, while nobody else can use it. After that,
   only `take_turn` and `try_turn` lend one, to one thread at a time.
   A sync that a signal interrupts counts as failed too. Blood's `std.os.sync` (0.0.30) would call
   `fsync` again and not tell us, so `disk/sync_once.blood` calls it for us.
   (Tests: the simulator stops at the first change of files without the lock, and at the first one
   after a failure.)
3. **Seeing a root does not make it durable.** After a failed directory sync and a restart, the new
   manifest is still visible in the page cache, but may never have reached the disk. On open, write
   the manifest to a new temporary file, sync it, rename it and sync the directory. Only then report
   the root. (Model: `trust_visible_root`.)
4. **Never reuse a leftover file.** It can read back correctly from the cache and still be missing
   from the disk. Write every table anew, and rename it over any file that has its name. On open,
   delete every table and temporary file that the root does not name. Do this after rule 3, not
   before: until the visible root is on disk, the previous root may be the only one that survives,
   and it needs its tables. Leave the lock file alone. (Model: `reuse_leftovers`,
   `delete_old_first`.)
5. **Compare the root with the caller's log on open.** The caller passes the highest LSN it has
   trimmed, and the highest it has ever held; both are zero for a new log, and equal for one that is
   fully trimmed. Refuse if the root is older than the trimmed LSN or newer than the highest. Check
   this **before changing any file**, so that a refusal destroys nothing. The first LSN still in the
   log would not do: LSNs may have gaps, so an ordinary gap would look like a missing record.
   (Model: `IgnoreLogStart`, `ignore_log_end`.)
6. **Verify the hash of everything read from disk,** including which table it is supposed to be. A
   table's name is its hash, so a valid table in the wrong place is still caught.
7. **One process per directory.** Hold an exclusive lock from open to close. After taking it, check
   that the lock file still has its name, because an unfinished `create` may have been cleared away
   in between.
8. **Creating a store and opening one are different calls.** `create` publishes an empty root before
   it returns. `open` refuses a directory without a manifest, so a lost manifest never looks like a
   new store. A crash during `create` leaves a directory that only `create` accepts, and only if the
   log was never trimmed. `create` does not reuse that directory: it deletes it and makes it again.
   It deletes the files that an unfinished `create` can leave, one by one, and then the directory,
   which fails if there is anything else. Rule 3 holds for the directory's own name too. If syncing
   the name failed before the crash, the directory is visible, a second sync succeeds, and a power
   loss takes the whole store. So `create` refuses a directory that it did not make itself, since it
   would have to delete it. An import leaves tables without a manifest, so it marks its directory
   first: see [Exports](#exports). The directory above is locked from before the name is made until
   it is synced, and others that make a directory there wait. Otherwise, if the sync of one failed,
   the kernel could forget the names of both, and the sync of the other would succeed. A program that
   does not take that lock can still use a new directory before it has its own lock. So once it is
   locked, it must hold nothing but the lock.
9. **Check on open that every table the root names is there** and not cut short, by reading its
   index from the end of the file. Blocks are checked when they are read.
10. **Keep room for a manifest.** Opening a store writes its manifest again (rule 3) before it may
    delete leftovers (rule 4). On a full disk that would fail, although deleting them would free the
    space. So the file `reserve` takes up as many bytes as the manifest, and writing a manifest
    starts by deleting it. When a new root is published, the next reserve is written before the
    rename. If either does not fit, the old manifest stays, and so does the room to write it again.
    Opening a store makes the reserve last, after deleting leftovers, and syncs its name.

The caller has one matching duty: **make a record durable in the log before applying it.** Otherwise a
power loss can leave the store ahead of its own log.

Rule 3 has a limit. The tables a visible manifest names were synced before it was written, so
republishing only has to make the name durable. If that ever changes, the tables must be rewritten.

## Exports

An export has a promise of its own: **once `copy_to` returns, the export survives a crash or power
loss, and so do those that were reported before it.** `import` makes the same store from it, or
refuses. "Model" now means a planted bug in `engine/tests/export_order_tests.blood`.

11. **Hold the root while copying it.** Its tables stay in the store's directory until the hold is
    released, whatever the store publishes meanwhile. The hold is in memory only, so a crash leaves
    nothing of it. Closing the store ends it, and an export that then finds a table gone reports
    `StoreClosed`, not corruption.
12. **Export in this order:** write each table to a temporary name, sync it, rename it; sync the
    directory; write the manifest in the same way; sync the directory again; only then report. So a
    manifest that is there always has its tables. The temporary name matters for tables too: one
    that an older export names may be written again, and must not be lost on the way.
    (Model: `write_in_place`, `skip_table_names`, `rename_manifest_early`, `report_export_early`.)
13. **Keep only tables that the newest export names.** Its manifest was written after its tables
    were durable, and none of them is written again while it is the newest. Any other table is
    written again, as rule 4 says of leftovers. The manifest is always written again, as rule 3
    says. After a failed sync, an export starts again from the beginning. (Model: `trust_leftovers`,
    `trust_visible_manifest`, `retry_sync`.)
14. **Refuse to add to a damaged directory.** If the newest manifest is damaged, or a table it names
    is missing or has the wrong length, `copy_to` fails with `TargetDamaged` and changes nothing,
    except to make a missing lock file, even if the new root does not need that table. Replacing the
    table would make rule 13 unsafe: after another crash, the replacement would look as if it could
    be trusted. If there is a file that no export writes, `copy_to` fails with `Taken`.
15. **Check every byte that is copied,** on export and on import, against the root's hash, and the
    length of its file. Tables that an export keeps are not read again.
16. **Mark a directory before filling it,** and make the mark durable before the first table. Until
    there is a manifest, the mark says that everything in the directory can be deleted. Without it,
    tables without a manifest are a store that lost its manifest, and are left alone. An unfinished
    directory is emptied and used again, not deleted: a deletion can reach the disk in any order, so
    a power loss could bring back the tables without the mark. Its name is durable, because the mark
    was written after it. The mark is a file with a text of ours, and next to it only files with
    names of ours may be deleted. Once there is a durable manifest, the mark is removed, and that is
    made durable before anything is reported. Otherwise a store that later lost its manifest would
    look unfinished. `open` and `create` remove a mark that they find. [Known gaps](#known-gaps)
    has the one case in which it can come back.
17. **An import publishes like a new store:** tables, their names, manifest, name. Rules 1, 3, 5, 6
    and 10 hold. It compares the root with the caller's log before it makes anything.

What a crash leaves behind:

| crash during | left in the store | left in the target | then |
|---|---|---|---|
| an export | nothing | tables that no manifest names, and the file `new` | Export again. Tables that the new root needs are written again. The others stay. |
| the first export to a directory | nothing | the same, and the mark | The next export empties the directory. |
| an import | | a directory with the mark and without a manifest | `open` refuses with `NoManifest`. `import` empties the directory and starts again. |
| the end of an import | | a whole store, perhaps with the mark | `open` works, and removes the mark. |

**Not covered:** several machines that export to one directory at the same time, since the lock may
not reach across a network file system; and damage in tables that an export keeps, which only an
import finds.

## Faults

- **Tolerated:** no reported record is lost, and the caller does nothing unusual.
- **Stops:** the store stops or refuses to open, and says why. Nothing wrong is served.
- **Not covered:** we make no promise.

| fault | response | how |
|---|---|---|
| Process killed at any point | tolerated | replay |
| Power loss; unsynced data lost, torn or reordered | tolerated | rule 1, then replay |
| A name is lost although its file was synced | tolerated | rule 1 |
| Sync of a file or directory fails | stops; reopen and replay | rules 2, 3 and 4 |
| Write fails, or is short and cannot be finished | stops; reopen and replay | the file is a leftover (rule 4) |
| Interrupted system call | tolerated, with a gap for syncs | retry the call; see [Known gaps](#known-gaps) |
| Too many open files (`EMFILE`) | stops; reopen and replay. A read fails, and works again once there are descriptors | rule 2 |
| The file system takes no more changes (`EROFS`), as ext4 does after an error | stops; reads go on; it can be opened again once the file system takes changes | rule 2 |
| The disk answers late, or hangs for a while | tolerated: once the helper is late, records wait for it, a little each; reads that need no file go on | see [below](#a-slow-disk) |
| Disk full | stops, with `DiskFull`; it can be opened again at once, and the replay fits about as far as it did before | rule 10 |
| Read fails | stops | reported as a read error, not as corruption |
| Bits change on disk | stops, when the data is read | rule 6 |
| A write lands in the wrong place, or a read comes from it | stops, when the data is read | rule 6 |
| A read returns old contents | stops for a table; for the manifest, opens an older root | rules 5 and 6 |
| A table or manifest is missing | refuses to open | rules 8 and 9 |
| **Disk reports a sync it did not do** | stops, if the surviving root is too old or a table it names is lost; otherwise tolerated | rules 5, 6 and 9 |
| Second process opens the directory | the second is refused | rule 7 |
| A table of the store is damaged | the export fails with `Corrupt`; the store goes on until it reads that table | rule 15 |
| An export is damaged, or a file of it is missing | `import` refuses with `Corrupt`; `copy_to` refuses if it notices | rules 14 and 15 |
| Data nobody reads goes bad | detected by an export that copies it; otherwise not yet | a background check is later work |
| Memory errors, or a bug in the kernel, Blood or BLAKE3 | not covered | comparing root hashes between replicas catches some |
| A table's filter that is wrong when it is hashed, from a memory error or a bug | not covered: a lookup may say that a key is absent | tests that every key passes; compressed blocks are read back when they are made, but a filter is not; comparing root hashes between replicas catches a memory error, not a bug that they share |
| Someone edits the files on purpose | not covered | |

### Known gaps

**The reserve can be lost to another program.** It is free for a moment while a manifest is written.
If the process dies in that moment and something else fills the disk, the store does not open until
there is room again. Nothing is lost. A file system that never writes in place may also need space
to delete a file, and a reserve does not help there.

**A failed sync by another program can hit a new directory.** Creating a store, an import or a first
export syncs the directory above, and rule 8 keeps users of `xf` from doing that at the same time. A
program that does not take the lock is not kept out. If it syncs the directory above between the
making of a name and our sync, and fails, our sync can succeed without the name, and a power loss
then takes a directory that was reported. The same holds for several machines on a network file
system, where the lock may not reach. Nor do we sync anything further up: the directory above must
itself be durable.

**A mark can come back.** If the sync that removes a mark fails, the next `open` no longer sees it,
and a power loss can bring it back. The `open` after that removes it. Only if the manifest is lost
before then are the tables taken for unfinished ones.

## How we test it

Each step fakes less than the one before, and finds different bugs.

| | method | finds | status |
|---|---|---|---|
| 1 | **Model of publishing,** with separate cache and disk | mistakes in the rules | **done**: `engine/tests/publish_order_tests.blood`, and `engine/tests/export_order_tests.blood` for exports; the code is held to both, see below |
| 2 | **Crash at every step** on Blood's simulated disk (`std.sim.sim_fs_cut_sweep`) | code that breaks the publish order | **done** for writing one root over another: `disk/directory_tests.blood`; step 3 stops the whole store at every step |
| 3 | **Our own faulty disk,** driven by a seed, under the whole store | bad reactions to combined faults | **done** for creating, publishing, opening and deleting, and for a disk that fills up at any point: `disk/store_tests.blood`. The same for exports and imports: `disk/export_tests.blood` |
| 4 | **LazyFS** on Linux, killing the process and dropping the page cache | mistakes about the real file system calls | **done**: `trial/crash.sh`; three seeds, 180 lives of which 108 were killed, and unsynced data dropped after 135 of them. 20 stores were made from exports, and all 479 exports that were reported could be imported. With a helper thread in a random half of the lives: three more seeds, 180 lives of which 163 were killed, and all 842 exports could be imported |
| 5 | **Faulty block devices** (`dm-flakey`, `dm-log-writes`) under ext4, XFS and Btrfs | differences between file systems | **done** for lost power, with `dm-log-writes`: `trial/replay.sh`, see [below](#what-a-lost-disk-holds); and for syncs that fail, with `dm-flakey`: `trial/flakey.sh`, see [below](#when-a-real-sync-fails) |
| 6 | **Resetting a virtual machine** during writes, many times | what the others miss | before production |

Every run in steps 2 to 6 checks the same thing: after recovery and replay, the root hashes equal
those of a store that saw no faults, or the store refused to open for a reason in the table above.
The faults a run injects decide which of the two is allowed. A refusal after only tolerated faults
is a bug.

### What the model covers

It publishes one root with one table, under up to three faults of any kind at any step: a failed
sync, a restart that keeps the page cache, a power loss that drops it, or a log that loses its end.
A table's contents and its name in the directory are synced, lost and saved apart. That is 223
states, all checked. The nine planted bugs above break it on an honest disk. A second version adds
syncs that report success and do nothing. There, the store may refuse to open, but never serves a
gap; without rule 5, it does.

It assumes that a rename is atomic and that a completed sync is permanent. It does not cover more
than two roots, creating a store, corruption or running out of space.

The model of exports puts one export on top of two, under the same three faults: 1,232 states. The
new export may also be older than those two. The seven planted bugs named above break it. It does not
cover making the directory, the mark, or imports.

The code is held to both models. `disk/tests/publish_conformance_tests.blood` and
`disk/tests/export_conformance_tests.blood` run the real store and the real export on a disk that
follows a script. From every state of the model, the code takes every step that the model has, and
the disk must then hold what the model says. A change to the order of the steps in the code fails
there until the model changes too, and the model then has to pass its own checks.

### Why we need our own faulty disk

Blood's simulated disk (0.0.19) covers a lot: power loss with torn and reordered writes, unsynced
names, failed and short writes, failed reads, a full disk and locks. Two gaps matter to us:

- **Its failed sync does not behave like Linux.** By default the data stays waiting, so a second sync
  really writes it. With `drop_dirty_on_sync_eio`, programs see the old contents at once. On ext4
  and XFS the new contents stay visible and are never written. A store that breaks rule 2 or 3
  could pass on the simulated disk and lose data on a real one.
- **It has no lying syncs, changed bits, misplaced writes or stale reads.**

So we have our own disk, in `disk/tests/faulty_disk_tests.blood`. This is our version of a Jepsen
nemesis. A test makes a chosen fault strike the nth call that it can strike, so a sweep covers every
sync and every step, and a seed decides what luck saves in a power loss.

It replaces Blood's simulated disk below `std.sys.SimFs`. The other design was a layer that passes
calls on to that disk and adds faults. We rejected it because such a layer cannot make the disk
below forget data that it still holds, or keep one name of a directory while losing another.
Reconsider this if Blood's disk gains a failed sync that behaves like Linux.

It is harsher than most file systems: syncing a file does not sync its name, and unsynced changes
reach the disk in any order. It tracks file contents in blocks of 16 bytes, so that even small files
tear. It can run out of space, and counts a deleted file until its deletion is on disk. It lists a
directory in any order, runs out of descriptors, and turns read-only.

A signal can interrupt each of its calls. That is harsher than a real system, where Blood makes such
a call again by itself, unless it was a sync. A disk that does only a part of what a read or a write
asked for is a layer above it, in `disk/tests/odd_calls_tests.blood`.

`disk/tests/damaged_files_tests.blood` damages files between two lives of a store: a block of zeros
in a table or the manifest, two tables that swapped their names, and a lock, a reserve or a mark that
is empty, cut short or full of something else.

### A slow disk

`disk/tests/slow_disk_tests.blood` gives the helper a disk that takes far longer than the records
need. The waits must be spread: no record may wait for more than a fifth of what all records of its
cycle wait. Then real threads run on a disk whose syncs hang now and then. While one hangs, records
must still be applied, and reads that need no file must go on.

A record can wait at all only because it does not touch the disk itself.
`disk/tests/quiet_apply_tests.blood` counts what `apply` asks of the disk while a helper keeps up: to
delete one file at most, and nothing else. A record with a checkpoint is the exception, since it
makes the tables of its own root. A seal leaves these to the helper, and the same test counts that it
too deletes one file at most. A record that is only tried asks nothing at all.
`rust/tests/non_blocking.rs` stops the helper in the middle of a flush and of a compaction, and
checks that seals, tried records and `progress` return at once.

LazyFS loses the contents of files that were not synced, but not their names, and it never fails a
sync. So it adds a check of the real system calls, and does not replace our own disk. To see that it
bites, we built the store without syncing its tables: it refused to open after the first crash. We
also built it without syncing the files of exports: the next export was refused after the first one.

We also broke rules 1 to 8 and 10 in the code, 24 bugs one at a time, and each made a test fail. Rule
9 cannot be left out: the engine needs the index of every table to read anything.

We did the same with the rules for exports: 32 bugs, of which tests caught 31. The last one deletes a
whole tree where `create` removes an empty directory. It only matters if another process comes in at
that very moment, which our disk does not simulate. Not locking the directory above, not waiting for
that lock, and releasing it before the sync are caught too.

`disk/tests/faulty_writer_tests.blood` checks the disk itself:

- Without faults, it agrees with Blood's disk on random calls.
- A tiny writer that follows the rules keeps every reported root, with a failed sync at each sync, a
  crash at each step, and both together.
- The same writer is caught when it breaks rule 2 or 3, and on a lying disk when it breaks rule 5.

### What a lost disk holds

`trial/replay.sh` runs a store on a real file system, on a device that logs every write and flush.
Then it plays the log up to each flush in turn, mounts what the disk would have held, and opens the
store. It must have every root that it had called durable, and every pair must read. The newest
export that was reported must import. After the rest of the log, the roots and the contents must be
those of a store that nobody disturbed. Each disk is checked once more with a random part of the
writes that came after the flush, whole or torn between sectors of 4 KiB.

On Linux 7.0, the store kept every promise: 1,000 records with a helper thread and 1,000 without, on
each of the three. That made 6,014 flushes on `334912d`, and 6,065 on `3afcea8`, where the helper
also publishes. No reported export was lost.

To see that it bites, we left out one sync at a time:

| left out | ext4 | XFS | Btrfs |
|---|---|---|---|
| syncing the contents of tables | caught | caught | caught |
| syncing the contents of the manifest | caught | caught | caught |
| syncing the directory after the manifest has its name | caught | caught | caught |
| syncing the directory after an export has its name | caught | caught | caught |
| syncing the names of tables before the manifest (rule 1) | missed | missed | missed |

The last one is missed because these file systems happen to write changes of names in the order in
which they were made. POSIX does not promise that. Our own faulty disk catches it.

A helper thread can hide a missing sync, because its own syncs make other changes durable too: with
one, XFS and Btrfs passed the first export without its sync, and failed only at a later one. So run
it with and without a helper.

With `import` as its last argument, the script logs a store that is being made from an export, and
what that store does afterwards. Until the import is reported, the disk must hold either a whole
store or none, and then the import must start again on the same disk. We made one import on each
file system with a helper and one without, and each store applied 300 records after that. All 2,116
flushes passed. On 337 of those disks there was no store yet.

Here too we left out one sync at a time, now without a helper:

| left out | ext4 | XFS | Btrfs |
|---|---|---|---|
| syncing the contents of tables | caught | caught | caught |
| syncing the contents of small files: the mark, the manifest and the reserve | caught | caught | caught |
| syncing the directory after the manifest has its name | caught | caught | caught |
| syncing the directory after the mark has its name (rule 16) | missed | missed | missed |
| syncing the directory above after making the new one (rule 8) | missed | missed | missed |
| syncing the names of tables before the manifest (rule 1) | missed | missed | missed |

The last three are missed because the next sync of anything also writes these names, in the order in
which they were made. Our own faulty disk catches them.

It needs root and the kernel module `dm-log-writes`. Its disks are files in memory, so that nothing
else on the machine is touched.

### When a real sync fails

`trial/flakey.sh` runs a store on a real file system on a disk that fails every write for a while,
again and again. The store must stop as soon as a sync fails. Then the disk works again, and the
next process opens the store: often after mounting again, and otherwise with what the kernel still
has in memory but never wrote. It must have all that it had called durable, and every read must be
right.

On Linux 7.0, that held in 90 rounds on each of ext4, XFS and Btrfs, three quarters of them with a
helper. A failed sync stopped the store in all 270. In 96 of them the next process opened it without
mounting again.

To see that it bites, we let the store sync a table again after a failure, which rule 2 forbids.
On ext4 the second sync succeeds and the table is lost, and each of three runs caught that within 14
rounds. XFS and Btrfs hid the mistake in all six runs. XFS shuts itself down when a flush fails, so
there every later sync fails too.

With `strace`, we also let a signal interrupt one sync. The store stopped there. Before it called
`fsync` itself, it went on.

`trial/interrupt.sh` does the same to nine other kinds of calls, such as opening, reading, writing,
locking and renaming, many times each. The store did not notice, and ended with the same contents.

### When processes fight over a store

`trial/race.sh` starts three processes that all want the same store, first to make it and then to
open it again and again. Some are killed, and others take their place at once. Whoever has the store
writes each step to a trace that they share. If two ever had it at once, their lines would mix.

In 100 rounds on ext4, 561 processes were killed, 152 of them while they had the store. It changed
hands 676 times and never had two holders. Whoever opened it found all that was durable, and the last
contents were right. Without the lock of the store, or without that of the directory above, this
fails within five rounds. It does not notice if a process forgets to check that the file it locked
still has its name (rule 7). Our own faulty disk does.

### Days with more data than memory

`trial/soak` keeps two replicas of a store going for a day with far more data than memory, kills
them again and again, and compares every byte that they return with what the log says. Its
[README](../trial/soak/README.md) says how.

It ran twice for 24 hours, on ext4 with Linux 7.0. The two replicas shared 16 GiB of memory.

| | first run, engine `721945b` | second run, engine `a8d1c93` |
|---|---:|---:|
| records that each replica applied | 48,725,454 | 50,761,031 |
| files of each at the end | 78 GiB, 14,300 tables | 78 GiB, 14,400 tables |
| kills | 94 | 93 |
| power cuts, played to one replica | 108 | 108 |
| times that it was deleted and made again from an export | 5 | 5 |
| roots that both had, all equal | 13,747 | 15,083 |
| reads of a key, in millions | 536 | 545 |
| scans, in millions | 178 | 180 |
| scans over all of the data | 218 | 214 |
| longest time to apply a record, in seconds | 11.0 | 9.8 |
| most memory that one process had | 4.2 GiB | 4.4 GiB |

- Every read was right, and after each kill and power cut the store came back with all that it had
  called durable.
- From the sixth hour to the last, 99 % of the records took about 6 ms or less.
- The slowest records carry a checkpoint, which has to finish the compaction of the whole cycle
  first.
- Open files did not add up. A process had at most 14 in the first run. In the second it had 78,
  because the store now keeps up to 64 tables open between reads.
- The memory of a process grew by about 150 MiB an hour at 570 records a second, until it was
  started again. It was not a leak. The index of a table had one small allocation for each block of
  16 KiB, and Blood's allocator uses the memory of such pieces again only once a whole group of them
  is free. In 0.0.1 an index is one buffer. After 420,000 records at 1/64 of this size, that
  allocator holds 26 MiB instead of 364, and an old process has no more memory than a new one.

The first run stopped once, after four hours, because of a mistake in the soak itself: it handed an
import a position of the log that was too old, and the store refused it.

Both ran before the memtable became a B+ tree in slabs, and before an index was one buffer. Those
have passed the simulator, runs with planted bugs, and the
[soak of 16 minutes](../trial/soak/README.md), but no day like these.

## Open question

**Should the store survive losing its newest root?** It could keep the previous root and report
`lsn_durable` one root late. A disk that lies about the last sync would then cost a longer replay
instead of a refusal to open. The price is one more root's worth of log and of old tables. The
default for now is no.

## Sources

- Rebello and others, [Can Applications Recover from fsync
  Failures?](https://www.usenix.org/conference/atc20/presentation/rebello) (USENIX ATC 2020): what
  ext4, XFS and Btrfs do after a failed sync.
- Ramos and others, [When Amnesia Strikes](https://www.vldb.org/pvldb/vol17/p3017-ramos.pdf) (VLDB
  2024), and [LazyFS](https://github.com/dsrhaslab/lazyfs). LazyFS is a separate project that
  [Jepsen can drive](https://jepsen-io.github.io/jepsen/jepsen.lazyfs.html).
- TigerBeetle, [VOPR](https://docs.tigerbeetle.com/about/vopr): injecting storage faults into a
  whole simulated system.
