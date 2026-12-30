# The soak

Runs two replicas of a store for days on one machine, kills them again and again, and checks
everything that they return. The other tests are exact but small. This one is about what only shows
with time and size: leaks, growth, rare timing, and reads from a disk that holds far more than fits
in memory.

- **What is written.** Record `n` always writes the same (`src/model.rs`): puts, merges whose order
  matters, deletes, and values that the filter drops. There are keys that change every second, 64
  million that change every few hours, values from 8 bytes to 2 MiB, and a queue. What each key holds after
  any record follows from the numbers alone. So the check needs no copy of the data, and answers for
  every snapshot.
- **What is checked.** Threads read keys and scan both ways, from new snapshots and from ones that
  are minutes old. Another one scans all of the data, over and over. Every byte is compared, and so
  is every key that must be absent. After each start, the tables on disk must be exactly those of the
  manifest. No more of them may be open than `open_files_max` and the threads that read allow.
- **Two replicas.** They run in processes of their own with other settings: `a` with a helper and for
  hours at a time, `b` for seconds to minutes, sometimes without a helper, and sometimes in
  transactions. The roots that they define must be equal.
- **How lives end.** By closing the store, by `SIGKILL`, or for `b` by a power cut that is played to
  its file system (`power-cut.sh`). The log's side is kept on another disk: the store must come back
  with everything that it called durable, and with nothing that the log never had.
- **Copies.** `b` is deleted every few hours and made again from an export that `a` wrote while it
  went on.
- **What is measured.** Every 20 seconds, `samples-a.csv` and `samples-b.csv` get a row: time,
  process, records applied, records durable, applies per second, the time that half, 99 % and 99.9 %
  of them took and the longest in microseconds, gets, scans, MiB compared, sweeps over all of the
  data, expired snapshots, the process's own memory in KiB, open files, threads, and the store's
  files and MiB. Then the KiB that Blood's slabs for small blocks hold, those of them in use, and the
  KiB in use in glibc's heap. `checkpoints-a` gets each checkpoint record of `a` that did not come in
  a transaction: its LSN, microseconds, and the bytes written meanwhile.

At the end both replicas go on to the same record. Then each is opened once more, and one scan
compares all of it. The state directory then holds `PASSED`, or `FAILED` as soon as anything is
wrong. In that case the stores stay as they are.

```sh
cargo test --release                      # the model, against a map
cargo build --release                     # needs blood; the machine of the soak does not
./start.sh ME 1440 /mnt/nvme/soak /mnt/ebs/soak rate=3000
```

## The small soak

```sh
./small.sh            # 19 minutes, in memory: passes or fails by itself
./small.sh profile    # only its first minute, which counts allocations
./small.sh cases      # only 3 minutes of many small stores: see below
./planted.sh          # shows that it notices planted faults
```

A store has no clock. It ages by its cycles, and a small store goes through them faster. So
`small.sh` makes the memtable, tables, blocks, levels, number of keys and delays 64 times smaller.
The store then has about as many tables as the full soak, in the same levels. In 15 minutes, both
replicas apply what is 27 million records at full size. All reads and roots are checked as above.
Here `b` takes all kills and also writes the exports that it is made again from. `a` runs in one
process until the end, so that whatever builds up in it can be seen.

[`limits.tsv`](limits.tsv) has the most that each number below may be. The gate lets nobody raise one
without a reason in the commit. So lower them when the store gets better.

**First it counts allocations**, with Blood's own profiler, for one store without readers. The
counts hardly differ from run to run, so a small leak shows after a minute (`src/profile.rs`):

- **Bytes allocated for each byte written.** It rises if a store does more work than it did, or does
  it in smaller pieces.
- **Bytes that each cycle leaves behind.** Rust code is counted at the same point of each cycle. Blood
  code is counted at the end, against a new process with the same store. If it has too much, the
  places that allocated it are listed.

**Then it soaks.** At the end, `src/limits.rs` judges what `a` counted:

- **Lost files.** With all readers gone, `a` goes on for four checkpoints. A table that is on disk at
  each of them, and in none of their manifests, will never be deleted. There must be none, and no
  deleted table may still be open.
- **An old process beside a new one.** `a` ends once, and is opened again with the same data. The old
  process may have only a little more files and heap than the new one.
- **Slabs.** What Blood's allocator holds for small blocks has a limit in KiB. Each thread keeps a
  few slabs, however little is in use. But if many small blocks live long, the slabs grow without
  end. Those of the table indexes once did that, and later those of each table's keys.
- **Checkpoints.** What one writes, on average, beside the size of a memtable.

There are no limits in seconds, because those depend on the machine.

**On a disk.** `./small.sh disk DIR` runs for 40 minutes on the disk that has DIR. Both replicas
share 256 MiB, page cache included, and some lives of `b` end with a power cut. LazyFS plays those,
which needs Docker but not root: see `lazyfs.sh`. It has no limits, since the disk decides how far it
gets.

**What it cannot show:** sizes above 4 GiB, and how long an ordinary record waits. Records are large
beside such small cycles. The full soak is for these.

## A kept store

A full soak needs hours to fill its stores. `kept.sh` fills one as fast as the disk allows, keeps it,
and starts short full-size soaks from clones of it. The clones are hard links, so they take no space
on any file system. What a store holds depends only on its log, so filling it fast makes the same
files. What only shows in a process that runs for days still needs a full soak.

## Many small stores

```sh
cargo build --release --features small
target/release/xf-soak cases dir=/dev/shm/cases seconds=60 jobs=4
```

The soak has one configuration. Here each store has others, which follow from its seed
(`src/cases.rs`): records as large as the limit and one byte larger, tables of a few entries, cycles
of one record. It needs `strace`. One process applies the whole log. Others apply it to a second
store, and each of them is killed in the middle of a call to the system. Both stores must define the
same roots, come back with what they called durable, and return what a map holds. A failure prints
the command that runs the same store again. The settings, the records and the kill points are then
the same, but how the threads take turns is not. So a rare failure may need `repeat=N`.

`small.sh` does this for 3 minutes, with new seeds each time. Of eight planted faults, the small soak
missed two that these stores notice within seconds: a table deleted while work still needs it, and
deleted tables that stay open.

## Two commits

`./compare.sh OLD NEW` gives both the same records. It compares the roots, bytes written, bytes
allocated, allocations and tables, and says how much each has changed.

If a full soak finds something new, add a fault like it to `planted/` and make the small one notice
it. `--features medium` builds a soak at 1/16 without limits, to see whether a number depends on the
scale.
