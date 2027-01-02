# On real disks

A program, `xf.trial.main`, that runs a store on a real file system, and scripts that make life hard
for it. Each script says at its top how to run it and what it needs.

| what breaks it | |
|---|---|
| `crash.sh` | Kills a store on LazyFS again and again, and drops what it had not synced. |
| `replay.sh` | Checks what a store's disk held after every flush, also during an import, on ext4, XFS or Btrfs. Needs root. |
| `race.sh` | Lets processes fight over one store, and kills some of them. |
| `flakey.sh` | Makes the syncs of those file systems fail. Needs root. |
| `interrupt.sh` | Interrupts a store's calls to the system, as a signal does. |
| `pause-fsync.sh` | Holds one store's syncs for two seconds while its sibling in one `Env` goes on. |
| `simulate.sh` | Runs two stores, their readers and their exports on a faulty disk, in orders that seeds decide. |
| `fuzz.sh` | Fuzzes everything that decodes bytes, guided by coverage. |
| `boundary.sh` | Calls the C interface with anything, with a sanitizer in the store. |
| [`soak/`](soak/README.md) | Runs two replicas for days, kills them, and checks every read. `small.sh` does it in 16 minutes at 1/64 of the size, after 3 minutes of small random stores. |
| [`xf-soak cases`](soak/README.md#many-small-stores) | Runs many small stores with random settings, and kills their processes in the middle of calls to the system. |
| `planted.sh` | Plants the faults in `planted/`, and shows which of the checks notice each of them. `gate/run.sh quick` checks that every patch in `planted/` and `soak/planted/` still applies. |

| what it costs | |
|---|---|
| `run.sh` | Runs a program with a limit on memory, and says how it used the disk. |
| `disk.sh` | Measures the disk alone. |
| `export.sh` | Exports a store while it runs, and compares what a new process makes from an export. |
| `cost.sh` | Compares what calls cost from Blood and from Rust. |
| `profile.sh` | Profiles a command with hardware PMCs, user/kernel flame graphs, and syscall counts. |
| `nemesis.sh` | Runs adversarial performance probes and a seeded evolutionary cliff hunter in memory. |
| `soak/compare.sh` | Compares two commits: the roots that they define, and what the same records cost them. |

| the program | |
|---|---|
| `main.blood` | Its commands. |
| `workload.blood`, `measure.blood`, `phases.blood` | A stream of work, the times it takes, and which phase they go to. |
| `crash.blood`, `block_log.blood` | One life of a store that may be killed, and the disk as it was at some moment. |
| `race.blood` | One of the processes that `race.sh` lets fight. |
| `export.blood`, `helper.blood`, `cost.blood` | Exports, work on another thread, and what single calls cost. |
| `nemesis.blood` | In-memory adversarial performance probes and evolutionary cliff search. |

To measure a store:

```sh
blood build xf.trial.main -o /tmp/xf-trial/trial
/tmp/xf-trial/trial workload MIB | /tmp/xf-trial/trial measure DIR
```

`DIR` must not exist, and belongs on the disk to measure.

On a machine that others measure on too, run every benchmark, and any large build, through
`bench-lock`, so that one runs at a time. The file says how.
