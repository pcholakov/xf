"""Generate all 12 Kokoro-82M (bf_isabella) 48kHz stereo VO clips for Launch Video v4."""
import json
import os
import subprocess
import numpy as np
import soundfile as sf
import torch

if not hasattr(torch.jit, "script"):
    torch.jit.script = lambda fn=None, *a, **kw: fn if fn is not None else (lambda f: f)

from kokoro import KPipeline

OUT_DIR = "/Users/pavel/.gemini/antigravity/brain/77972f10-b161-4e15-a35a-55932ae28128/scratch/xf-video/launch_v4_audio"
os.makedirs(OUT_DIR, exist_ok=True)

VOICE = "bf_isabella"
SPEED = 1.04

CLIPS = [
    # Act 1: The Question & The Payoff
    ("a1_hook", "Three replicas. Same log. Why are their files all different?"),
    ("a1_why", "Battle-tested storage engines like Rocks D B already exist—so why build a new one? Because replicated databases already have a log, yet conventional engines compact on private schedules and write different bytes on every node."),
    ("a1_forest", "Feed the same log to X F, and every replica grows the exact same forest of sorted tables. Compare replicas with one two-hundred-fifty-six-bit hash, and copy only the tables a new node lacks."),
    # Act 2: What We Left Out — and Why
    ("a2_wal", "To guarantee that, we left three things out. Your database already has a log—so X F never built a write-ahead log of its own. The truth is in the log."),
    ("a2_clock_knobs", "Blood's compiler prevents the core engine from reading the system clock, ruling out clock-skew drift and keeping fault simulations reproducible. And there are no compaction tuning knobs—no compaction debt during bursts."),
    # Act 3: The Escapement
    ("a3_sched", "Only incoming log records trigger flushes and compaction. Writes collect in memory, flush at fixed logical counts, and fold level by level on a deterministic schedule."),
    ("a3_freeze", "No new records, no new compaction work."),
    ("a3_pace", "When compaction falls behind, X F slows writes a little, early, instead of stalling them later."),
    # Act 4: Bad Disks & 256 Shutters
    ("a4_crash", "Real disks fail, and the operating system page cache can drop dirty writes after a bad f-sync. So X F never trusts partial progress. On the first failed sync, it stops immediately, discards uncommitted work on restart, and replays straight from your log."),
    ("a4_shutters", "Fast replica, slow replica, crashed-and-replayed replica—all three converge on one two-hundred-fifty-six-bit root. At the same log position, one different byte flips the hash: compare roots, and divergence shows up at once."),
    # Act 5: The Gauntlet & Real-World Speed
    ("a5_gauntlet", "A Lean proof bounds compaction work—and caught a real bug in our planner. We've tested X F with model checks, sixty thousand fault seeds, eight thousand crash-replayed Linux flushes, a thousand planted bugs, and two day-long soaks."),
    ("a5_speed", "On a real workload, it matches Rocks D B on local N V M E with thirty-one percent less C P U on one store. Rocks D B still wins on E B S and multi-store memory; a shared node budget is next. We're not extra fast. Yet."),
    # Act 6: Closing & The Gag
    ("a6_blood", "A clean transfusion of proven systems ideas into a deterministic core—written in Blood, with thin C and Rust bindings."),
    ("a6_close", "Version zero-point-zero-one is live. Formats will change. Read the paper, and try to break it."),
]

pipe = KPipeline(lang_code="b", repo_id="hexgrad/Kokoro-82M")
durations = {}
total = 0.0

for name, text in CLIPS:
    chunks = []
    for _, _, audio in pipe(text, voice=VOICE, speed=SPEED):
        chunks.append(np.asarray(audio, dtype=np.float32))
    full = np.concatenate(chunks)
    tmp_wav = os.path.join(OUT_DIR, f"{name}_24k.wav")
    out_wav = os.path.join(OUT_DIR, f"{name}.wav")
    sf.write(tmp_wav, full, 24000, subtype="PCM_16")
    subprocess.run(
        [
            "ffmpeg", "-y", "-v", "error",
            "-i", tmp_wav,
            "-af", "highpass=f=75,acompressor=threshold=-16dB:ratio=2.5:attack=8:release=80,loudnorm=I=-16:TP=-1.5:LRA=7",
            "-ar", "48000", "-ac", "2", "-c:a", "pcm_s16le",
            out_wav,
        ],
        check=True,
    )
    os.remove(tmp_wav)
    dur = float(
        subprocess.check_output(
            ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "default=noprint_wrappers=1:nokey=1", out_wav],
            text=True,
        ).strip()
    )
    durations[name] = round(dur, 3)
    total += dur
    print(f"{name:16s} {dur:6.3f} s")

with open(os.path.join(OUT_DIR, "durations.json"), "w") as f:
    json.dump({"clips": durations, "total_vo_s": round(total, 3)}, f, indent=2)
print(f"TOTAL VO: {total:.3f} s across {len(CLIPS)} clips")
