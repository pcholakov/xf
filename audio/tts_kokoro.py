"""Generate crisp 48kHz stereo VO WAV clips using Kokoro-82M (local neural TTS)."""
import os
import subprocess
import numpy as np
import soundfile as sf
import torch

if not hasattr(torch.jit, "script"):
    torch.jit.script = lambda fn=None, *a, **kw: fn if fn is not None else (lambda f: f)

from kokoro import KPipeline

OUT_DIR = "/Users/pavel/.gemini/antigravity/brain/77972f10-b161-4e15-a35a-55932ae28128/scratch/xf-video/kokoro_audio"
os.makedirs(OUT_DIR, exist_ok=True)

VOICE = "bf_isabella"
SPEED = 1.04

CLIPS = {
    # Study 1 v2: active voice, concrete, zero "advances the store" or passive voice
    "s1v2_a": "Only incoming log records trigger flushes and compaction.",
    "s1v2_b": "Writes collect in memory, flush at fixed logical counts, and fold level by level on a strict schedule.",
    "s1v2_c": "When the log pauses, the engine stops. When compaction runs on a helper thread, writes pace themselves smoothly—steady latency instead of surprise stalls.",
    # Study 2 v2: clear PAGE CACHE vs DISK crash narrative
    "s2v2_a": "Real disks fail, and the operating system page cache can drop dirty writes after a bad f-sync.",
    "s2v2_b": "So X F never retries a failed sync. It locks the store immediately, leaving the manifest pointed at what truly landed on disk.",
    "s2v2_c": "After a power cut wipes memory clean, X F clears torn files and replays your log to the exact same root.",
}

pipe = KPipeline(lang_code="b")  # British English ('b') for bm_george

for name, text in CLIPS.items():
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
    dur = subprocess.check_output(
        ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "default=noprint_wrappers=1:nokey=1", out_wav],
        text=True,
    ).strip()
    print(f"{name:10s} {float(dur):6.3f} s  ({text[:50]}...)")
