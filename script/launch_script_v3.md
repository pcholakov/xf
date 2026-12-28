# `xf` v0.0.1 Flagship Launch Video — Master Storyboard & Script (v3)

**Target runtime:** ~2:20–2:30 (~305 spoken words at crisp, unhurried pace with visual/musical breathing room)
**Voice:** Kokoro-82M `bf_isabella` (or Pavel's own voice over the locked cue sheet)
**Aesthetic:** Tactile horological / watch-movement 3D hardware (honed obsidian/basalt, warm copper, brushed brass, ivory ceramic, cool glass) with slow smooth camera panning / subtle perspective drift, contrasted against high-energy graphic montage & Blood-style angled 3D perspective animated charts.
**Music:** Tight dark analog bass + watch escapement ticks through Acts 1–4; hard drop into 148–150 BPM dark synthwave / chopped drill-&-bass for Act 5's verification gauntlet & charts; moody dark synthwave outro in Act 6.
**Hard naming rule:** NEVER explain what `xf` stands for explicitly. Weave puns naturally (*exact same forest*, *the truth is in the log*, *extra fast*, *transfusion*) and let viewers connect the dots.
**Truth constraints (verified against `v0.0.1`):**
- Replicated stores already disable RocksDB's WAL; `xf` never built one.
- `engine/` has `caps: []` in Blood 0.0.23 (cannot read wall clock, randomness, or OS filesystem).
- Lean 4 proof bounds compaction work and caught a real overlap-grouping bug in the planner.
- Testing: model checking, 60k+ fault simulation seeds, 8,181 Linux crash-replayed flushes (6,065 running + 2,116 imports), 1,000+ planted mutations, 2× 24-hour 78 GiB soaks (15,083 shared roots in soak #2).
- Benchmarks (real-world recorded workload, no mention of Restate): ~200k rec/s on 16-CPU NVMe (20k/s single store), roughly level with RocksDB on local NVMe, 31% less CPU & ~25% less write amp on a single store; RocksDB still leads on 24-store EBS and 24-store memory (shared node memory is next).
- Experimental `v0.0.1`: formats will change without notice.

---

## Act 1: Why Build Another Storage Engine? (`0:00–0:30`)
**Visuals:**
- `0:00–0:06`: Cold open macro on gleaming watchmaker's basalt bench + flash of Study 3's blazing 34-dot constellation → crisp engraved **`xf`** stamp.
- `0:06–0:15`: Quick stark visual of two conventional nodes fed the same log: background timers fire out of sync, L0 piles up into amber backlog, finished files look completely different.
- `0:15–0:30`: Three horological cradles grow identical ivory table forests from the same copper log ribbon; one immutable table glides cleanly from Replica A to Replica B and up into a shared vault labeled `OBJECT STORAGE`. Slow, smooth lateral camera pan.

**Narration (~72 words):**
> "`xf` is a new embedded storage engine built from first principles for replicated systems. Wait—why build a new storage engine when battle-tested options like RocksDB already exist?
>
> Distributed databases already have a log. Yet ordinary engines compact on private schedules, stall unpredictably, and write completely different files on every node.
>
> Feed the same log to three `xf` replicas, and they grow the **exact same forest** of sorted tables, down to the last compressed byte. Verify seventy-eight gigabytes with a single 256-bit hash, copy only missing tables to new replicas, or share them straight in object storage."

---

## Act 2: What We Left Out — and What You Get (`0:30–0:54`)
**Visuals:**
- Three snappy mechanical rejections on the basalt bench with slow perspective drift and crisp distinct accent flashes (amber, ice-blue, crimson):
  1. **No WAL built:** duplicate log tape swept off the bench (`NO WAL`).
  2. **No wall clock:** brass clockwork gear tries to mesh with `engine/` and bounces off (`caps: []` — compile error).
  3. **No compaction knobs:** bank of brass rate-limiter dials (`level0_slowdown_writes_trigger`) pops off and vanishes.

**Narration (~68 words):**
> "To make that possible, we kept the engine small.
>
> Replicated materialization stores turn off their engine's write-ahead log anyway—so `xf` never built one. Everything flows from your external log: one recovery path, and **the truth is in the log**.
>
> The core engine provably cannot access the system clock, guaranteed by the Blood compiler. That rules out clock-skew drift and lets us simulate years of faults in minutes.
>
> And there are no compaction tuning knobs—no taking on debt during bursts only to stall at three in the morning."

---

## Act 3: The Escapement (`0:54–1:20`)
**Visuals:**
- Upgraded Study 1 (*Straight Light* / *The Escapement*): basalt trays engraved `MEM`, `L1`, `L2`, `L3`, `L4`. Copper blades drop, sort into one straight ribbon of light, fold even-then-odd, and old replaced slabs cleanly vanish as new ones seat (zero clipping).
- **Signature beat:** music cuts dead silent when incoming blades pause → the entire machine freezes mid-stroke → one blade lands → beat slams back in.
- Brass side carriage shows helper compaction running while incoming writes space out smoothly. Gentle continuous camera arc.

**Narration (~49 words):**
> "Only incoming log records trigger flushes and compaction. Writes collect in memory, flush at fixed logical counts, and fold level by level on a deterministic schedule. When the log pauses, the engine stops. When compaction runs on a helper thread, writes pace themselves smoothly—steady latency instead of surprise stalls."

---

## Act 4: Bad Disks & Instant Verification (`1:20–1:52`)
**Visuals:**
- `1:20–1:36` (**Study 2 v2 — *Crash Vault***): wide 3/4 cross-section with slow perspective pan. Translucent glass `PAGE CACHE` shelf over solid basalt `DISK VAULT`, brass `MANIFEST` pointer, `EXTERNAL LOG` tower on the right. Batch 1 drops into `DISK` and `MANIFEST` swings to it → Batch 2 hits `fsync → EIO`, crimson deadbolt slams `STOPPED` while `MANIFEST` stays unmoved → `POWER CUT` wipes `PAGE CACHE` blank → restart clears torn fragment and replays Batch 2 cleanly from `EXTERNAL LOG` into `DISK`.
- `1:36–1:52` (**Study 3 — *256 Shutters***): three cradles (fast, slow, crashed-and-replayed) lock identical 8×8 brass shutter plates → camera swings slowly down the brass rail → blazing 34-dot constellation on ivory ceramic → one single copper blade nudges a notch → middle shutter scrambles and constellation breaks → blade snaps back and constellation locks whole.

**Narration (~67 words):**
> "Real disks fail, and the operating system page cache can drop dirty writes after a bad `fsync`. So `xf` never trusts partial progress. On the first failed sync, it stops immediately, discards anything uncommitted on restart, and replays the changes straight from your log.
>
> Fast replica, slow replica, crashed-and-replayed replica—all three converge on one 256-bit root hash. Change a single byte anywhere, and the hash flips: divergence shows up immediately."

---

## Act 5: The Gauntlet & Real-World Speed (`1:52–2:14`)
**Visuals:**
- **BEAT DROP (150 BPM dark synthwave / chopped drill-&-bass):**
- `1:52–2:03`: Electric-teal & bone-white kinetic verification montage — Lean 4 proof catching the real overlap-grouping bug (bars snap cleanly under ceiling) → drum-synced hits: `60,000+` fault seeds · `8,181` Linux power-cut replays · `1,000+` planted bugs · `2× 24h` 78 GiB soaks (`15,083` matching roots).
- `2:03–2:14`: **Blood-style slow angled 3D perspective camera pan over 3 animated glowing graphs** drawing in real time (single-store throughput & CPU, 24-store NVMe/EBS vs. RocksDB, steady P99.9 pacing). Subtle footnote: `RocksDB still leads on 24-store EBS & memory · shared node budget next`.

**Narration (~55 words):**
> "A Lean proof bounds compaction work—and caught a real bug in our planner. Every build faces model checks, sixty thousand fault seeds, Linux crash replays, a thousand planted bugs, and day-long soaks.
>
> And it's already fast enough on real workloads—level with RocksDB on local NVMe, using a third less CPU on one store—and it'll only get **extra fast** as shared memory lands next."

---

## Act 6: Closing & The Gag (`2:14–2:28`)
**Visuals:**
- Music pulls back to a moody dark synthwave outro over the quiet, ticking horological bench.
- Quick understated brass maker's mark crediting prior art: `TigerBeetle · FoundationDB · RocksDB · Aeron · Jepsen`.
- Closing lockup: crisp **`xf`** mark, then a subtle crimson-copper pulse flows into a cheeky, dripping-red subtext: **`written in BLOOD`** (paired with the C / Rust badges), settling cleanly to `v0.0.1` + `pcholakov.github.io/xf`.

**Narration (~40 words):**
> "Standing on the shoulders of giants—a clean **transfusion** of proven systems ideas into a deterministic core, written in **Blood**, with thin C and Rust bindings.
>
> Version zero-point-zero-one is live. Formats will change. Read the paper, run the simulator, and try to break it."
