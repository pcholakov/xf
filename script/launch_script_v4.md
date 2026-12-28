# `xf` v0.0.1 Flagship Launch Video — Master Storyboard & Script (v4)

**Target runtime:** ~2:25 (exact Python word count: **361 words** -> ~122s of `bf_isabella` speech at ~177 wpm + ~23s of musical beats, silence freeze, power cut, and comedic pauses)
**Voice:** Kokoro-82M `bf_isabella` (or Pavel's own voice over the locked cue sheet)
**Through-line (Claude + Astra upgrade):** Follow **three replicas (`R1`, `R2`, `R3`)** from Act 1 through the entire film — `R3` crashes in Act 4, stays dark while the fault gauntlet slams, replays from the external log, snaps its 256-bit root hash into alignment with `R1` and `R2`, and shows only missing tables shipping to a new replica.
**Music:** Tight dark analog pulse + watch escapement ticks (Acts 1–4) → dead silence on log pause (Act 3) & power cut (Act 4) → 148–150 BPM dark synthwave / chopped drill-&-bass drop (Act 5) → moody dark synthwave outro + 2 silent beats for the `written in BLOOD` drip (Act 6).
**Camera rule:** Slow, continuous panning / gentle perspective drift on every 3D scene — never jarring, never static.
**Hard naming rule:** NEVER explain what `xf` stands for explicitly. Let *exact same forest*, *the truth is in the log*, *extra fast*, and *transfusion* speak for themselves.

---

## Act 1: The Question & The Payoff (`0:00–0:26`, ~60 words)
**Visuals:**
- `0:00–0:05`: Cold open on two conventional nodes receiving the same copper log ribbon — out-of-sync background timers flash, L0 piles up into amber backlog, and their finished table files look completely different.
- `0:05–0:15`: Smash cut to three gleaming horological cradles (`R1`, `R2`, `R3`) on a dark basalt bench growing **identical** ivory table forests from the same log ribbon, with a crisp engraved **`xf`** stamp.
- `0:15–0:26`: Slow lateral pan: `R1` and `R2` display matching 256-bit hash plates; one immutable table glides cleanly from `R1` to a fresh replica (incremental copy — only missing tables travel; subtle future hint: content-addressed tables ready for shared storage).

**Narration:**
> "Three replicas. Same log. Why are their files all different?
>
> Battle-tested storage engines like RocksDB already exist—so why build a new one? Because replicated databases already have a log, yet conventional engines compact on private schedules and write different bytes on every node.
>
> Feed the same log to `xf`, and every replica grows the **exact same forest** of sorted tables. Compare replicas with one 256-bit hash, and copy only the tables a new node lacks."

---

## Act 2: What We Left Out — and Why (`0:26–0:48`, ~54 words)
**Visuals:**
- Slow perspective drift across the basalt bench with three crisp accent flashes (amber, ice-blue, crimson):
  1. **No second WAL:** clean single copper log ribbon feeding straight into the store (`THE TRUTH IS IN THE LOG`).
  2. **No clock (`caps: []`):** brass clockwork gear tries to mesh with `engine/` and hits a solid keyway (`BLOOD COMPILE ERROR`).
  3. **No tuning knobs:** bank of brass rate-limiter dials (`level0_slowdown_writes_trigger`) lifts off and disappears.

**Narration:**
> "To guarantee that, we left three things out.
>
> Your database already has a log—so `xf` never built a write-ahead log of its own. **The truth is in the log.**
>
> Blood's compiler prevents the core engine from reading the system clock, ruling out clock-skew drift and keeping fault simulations reproducible.
>
> And there are no compaction tuning knobs—no compaction debt during bursts."

---

## Act 3: The Escapement (`0:48–1:14`, ~49 words)
**Visuals:**
- Upgraded Study 1 (*The Escapement* v2): basalt trays engraved `MEM`, `L1`, `L2`, `L3`, `L4`. Copper blades drop, sort into one straight ribbon of light, fold even-then-odd; replaced old slabs cleanly vanish (zero clipping!).
- **Signature 1.5s silence beat:** incoming blades stop → music cuts dead → no new work starts → one copper blade lands → beat slams back in.
- Brass side carriage runs helper compaction while incoming blades space out smoothly. Slow continuous camera arc.

**Narration:**
> "Only incoming log records trigger flushes and compaction. Writes collect in memory, flush at fixed logical counts, and fold level by level on a deterministic schedule. No new records, no new compaction work. When compaction falls behind, `xf` slows writes a little, early, instead of stalling them later."

---

## Act 4: Bad Disks & 256 Shutters (`1:14–1:46`, ~66 words)
**Visuals:**
- `1:14–1:30` (**Study 2 v2 — *Crash Vault*, on Replica `R3`**): slow perspective pan across translucent glass `PAGE CACHE` shelf over solid basalt `DISK VAULT`, brass `MANIFEST` pointer, and `EXTERNAL LOG` tower. Batch 1 drops into `DISK` → Batch 2 hits `fsync → EIO` (`STOPPED` crimson deadbolt, `MANIFEST` unmoved) → `POWER CUT` wipes `PAGE CACHE` blank → restart clears torn shard and replays cleanly from `EXTERNAL LOG` into `DISK`.
- `1:30–1:46` (**Study 3 — *256 Shutters***): `R1` (fast), `R2` (slow), and `R3` (crashed and replayed) lock identical 8×8 brass shutter plates → camera swings slowly down the brass optical rail → blazing 34-dot constellation on ivory ceramic → one copper blade nudges a notch → middle shutter scrambles and constellation breaks → snaps back whole.

**Narration:**
> "Real disks fail, and the OS page cache can drop dirty writes after a bad `fsync`. So `xf` never trusts partial progress. On the first failed sync, it stops immediately, discards uncommitted work on restart, and replays straight from your log.
>
> Fast replica, slow replica, crashed-and-replayed replica—all three converge on one 256-bit root. At the same log position, one different byte flips the hash: compare roots, and divergence shows up at once."

---

## Act 5: The Gauntlet & Real-World Speed (`1:46–2:10`, ~54 words)
**Visuals:**
- **150 BPM DARK SYNTHWAVE / DRILL-&-BASS BEAT DROP!**
- `1:46–1:57` (Electric-teal & bone-white kinetic montage): Lean 4 proof catching the real overlap-grouping bug (bars snap cleanly under ceiling) → drum-synced hits: `60,000+` fault seeds · `8,181` crash-replayed Linux flushes · `1,000+` planted bugs · `2× 24h` 78 GiB soaks (`15,083` matching roots).
- `1:57–2:10` (**One crisp Blood-style angled 3D perspective animated graph** with slow smooth pan): NVMe single-store & 24-store vs. RocksDB + `-31% CPU` callout, plus honest subtle note: `RocksDB still leads on EBS & multi-store memory · shared node budget next`.

**Narration:**
> "A Lean proof bounds compaction work—and caught a real bug in our planner. We've tested `xf` with model checks, sixty thousand fault seeds, eight thousand crash-replayed Linux flushes, a thousand planted bugs, and two day-long soaks.
>
> On a real workload, it matches RocksDB on local NVMe with 31% less CPU on one store. RocksDB still wins on EBS and multi-store memory; a shared node budget is next. We're not **extra fast**. Yet."

---

## Act 6: Closing & The Gag (`2:10–2:25`, ~27 words)
**Visuals:**
- Music pulls back to moody dark synthwave outro over the quiet, ticking horological bench.
- Understated brass maker's mark: `TigerBeetle · FoundationDB · RocksDB · Aeron · Jepsen`.
- Clean **`xf`** lockup → **2-second beat of near-silence** → subtle crimson-copper pulse drips into cheeky dark-red subtext: **`written in BLOOD`** (beside thin `C` / `Rust` marks) → settles to `v0.0.1` + `pcholakov.github.io/xf`.

**Narration:**
> "A clean **transfusion** of proven systems ideas into a deterministic core—written in **Blood**, with thin C and Rust bindings.
>
> Version zero-point-zero-one is live. Formats will change. Read the paper, and try to break it."
