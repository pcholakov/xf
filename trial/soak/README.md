# The soak

Runs two replicas of a store for days on one machine, kills them again and again, and checks
everything that they return. The other tests are exact but small. This one is about what only shows
with time and size: leaks, growth, rare timing, and reads from a disk that holds far more than fits
in memory.

- **What is written.** Record `n` always writes the same (`src/model.rs`): puts, merges whose order
  matters, deletes, and values that the filter drops. There are keys that change every second, 64
  million that change every few hours, values of up to 2 MiB, and a queue. What each key holds after
  any record follows from the numbers alone. So the check needs no copy of the data, and answers for
  every snapshot.
- **What is checked.** Threads read keys and scan both ways, from new snapshots and from ones that
  are minutes old. Another one scans all of the data, over and over. Every byte is compared, and so
  is every key that must be absent.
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
  files and MiB.

At the end both replicas go on to the same record. Then each is opened once more, and one scan
compares all of it. The state directory then holds `PASSED`, or `FAILED` as soon as anything is
wrong. In that case the stores stay as they are.

```sh
cargo test --release                      # the model, against a map
cargo build --release                     # needs blood; the machine of the soak does not
./start.sh ME 1440 /mnt/nvme/soak /mnt/ebs/soak rate=3000
```
