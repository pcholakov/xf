# `xf` v0.0.1 Launch Video — Handoff & Production Guide

## Current Status (2026-12-28)

- **`xf` v0.0.1 is live:** https://github.com/pcholakov/xf/releases/tag/v0.0.1 (`main` is at `3673abd`, all docs tightened and all `Transfusion` mentions dropped from the main repo).
- **Script locked (v4):** `script/launch_script_v4.md` — 361 verified spoken words, ~2:42 (`162.0s`) total runtime (`147.1s` of `bf_isabella` speech + ~15s of intentional silence drops & comedic beats), independently reviewed by **Claude Opus** (`script/review_script_claude.md`) and **Astra** (`script/review_script_astra.md`).
- **First full 6-act concept preview rendered & spot-checked:**
  - Scene source: `scenes/xf_launch_v4.blood`
  - 6-act contact sheet: `stills/launch_v4_stills.png`
  - Fast `640×360` @ `15 fps` (`spp: 8`, `denoise_passes: 2`) preview rendered in **83.9s** (~28.9 fps on Apple Silicon MetalRT).
- **Next step:** Pavel watches the `360p15` concept preview, gives timestamped feedback/edits, we iterate rapidly at `360p15` (~84s/pass), then promote to the final **`1080p30`** (`spp: 20–24`, `denoise_passes: 4`) master render!

---

## Locked Creative & Editorial Rules

1. **Aesthetic:** Tactile horological / watch-movement 3D hardware — honed obsidian/basalt, machined copper, brushed brass, ivory ceramic, cool translucent glass (`PAGE CACHE`), crimson accent reserved strictly for faults (`fsync → EIO`, `STOPPED`) and the closing `BLOOD` gag. Zero PowerPoint/slide boxes.
2. **Camera motion:** Vary angle, perspective, and rate of movement per act (slow continuous panning / gentle perspective drift — never static, never jarring).
3. **Hard naming rule:** **NEVER explain or spell out what `xf` stands for** in voiceover or on-screen text. Let phrases like *exact same forest*, *the truth is in the log*, *extra fast*, and *transfusion* sit naturally so viewers make the connection themselves.
4. **Prose & accuracy discipline (same bar as `docs/STYLE.md`):**
   - Active voice, concrete systems language (no *"no clock drives this machine"*, no *"advances the store"*, no *"half the light goes out"*).
   - Never imply Restate endorsement or mention Restate in the video ("on a real workload").
   - Honest WAL framing: replicated stores disable RocksDB's WAL anyway, so `xf` never built one.
   - Honest verification framing: cumulative test counts (*"We've tested `xf` with… two day-long soaks"*, not *"every build"*); `8,181` crash-replayed Linux flushes; comparing roots proves replica agreement (imports verify bytes on disk).
   - Honest object-storage framing: don't claim a shipped object-storage backend (`v0.0.1` exports to a directory).
   - Honest benchmarks: ~200k rec/s on 16-CPU NVMe (20k/s single store, 31% less CPU), level with RocksDB on local NVMe; RocksDB still leads on 24-store EBS & multi-store memory ("a shared node budget is next. We're not extra fast. Yet."). Show ONE clean Blood-style angled 3D perspective animated graph, not 3 cramped charts.
5. **Voice:** **Kokoro-82M `bf_isabella`** (British female, speed `1.04`, local neural TTS via `uv`). Pavel approved this voice (may optionally record his own voice over the locked cue sheet later).
6. **Music:** **148–150 BPM dark synthwave / chopped drill-&-bass** (`audio/make_launch_v4_music.py`), with frame-exact silence drops:
   - Act 3 log-pause freeze (`69.2–73.2s`)
   - Act 4 power cut (`90.3–91.7s`)
   - Act 5 hard 150 BPM drop (`113.5s`)
   - Act 6 quiet beat (`153.9–155.1s`) for the dripping crimson `written in BLOOD` gag.
7. **Key visual fixes already incorporated into `xf_launch_v4.blood`:**
   - Act 3 (Study 1): replaced old slabs cleanly sink/vanish before merged slabs seat (zero clipping/ghost blocks), plus engraved `MEM / L1 / L2 / L3 / L4` tray labels.
   - Act 4A (Study 2 v2): right-hand log tower is labeled **`EXTERNAL LOG`** (NOT `WAL LOG`), with slow curved perspective pan over `PAGE CACHE` glass shelf + `DISK VAULT` + brass `MANIFEST` pointer.

---

## Reproducing & Rendering

### 1. Bloodshot Setup
All `.blood` scenes were built and verified against **`anomalyco/bloodshot`** at commit:
```text
50eb03fc3e4da1bdccef8dbaa6f1d01db68d20c4
```

Clone Bloodshot and drop `scenes/xf_launch_v4.blood` into `src/examples/flagship/` (auto-discovered via Bloodshot's `src/package.blood` glob):
```sh
git clone https://github.com/anomalyco/bloodshot
cd bloodshot && git checkout 50eb03fc3e4da1bdccef8dbaa6f1d01db68d20c4
cp /path/to/launch-video/scenes/xf_launch_v4.blood src/examples/flagship/
```

**Important paths note:** `scenes/xf_launch_v4.blood`, `audio/tts_launch_v4.py`, and `audio/make_launch_v4_music.py` currently reference the original scratch output directory:
```text
/Users/pavel/.gemini/antigravity/brain/77972f10-b161-4e15-a35a-55932ae28128/scratch/xf-video
```
Update `VO_DIR` / `OUT_DIR` constants (or pass paths) when moving to a new workspace directory! (If running on the same Mac, the already-rendered `15 MB` web preview is at `.../scratch/xf-video/xf_launch_v4_web.mp4` and the cached `bf_isabella` WAVs are already in `.../scratch/xf-video/launch_v4_audio/`.)

### 2. Regenerate Kokoro `bf_isabella` VO Clips (~20s)
Note: `audio/tts_launch_v4.py` includes a 2-line `torch.jit.script` compatibility shim needed for PyTorch 2.10+ + `spacy_curated_transformers`.
```sh
uv run --python 3.12 --with "kokoro>=0.9.4" --with soundfile --with pip python3 audio/tts_launch_v4.py
```

### 3. Regenerate the 162s Dark Synthwave / Drill-&-Bass Bed (~5s)
```sh
uv run --with numpy python3 audio/make_launch_v4_music.py
```

### 4. Build & Render in Bloodshot (macOS Apple Silicon MetalRT)
```sh
# Build
./scripts/bloodshot build xf_launch_v4

# Inspect single frame (seconds)
./scripts/bloodshot frame xf_launch_v4 24.0s --size 640x360 --scale 1

# Fast concept preview (~84s for full 162s at 360p15, spp: 8)
./scripts/bloodshot render xf_launch_v4 xf_launch_v4_preview.mp4 --size 640x360 --scale 1 --no-verify --timeout 900

# Compact web H.264/AAC encode (~15 MB)
ffmpeg -y -i xf_launch_v4_preview.mp4 -c:v libx264 -preset fast -crf 23 -pix_fmt yuv420p -movflags +faststart -c:a aac -b:a 160k xf_launch_v4_web.mp4
```

**To promote to final HD master (`1080p30` or `720p30`):**
In `scenes/xf_launch_v4.blood`, change:
- `fps: 15u32` → `fps: 30u32` in `CanvasSpec`
- `spp: 8u32, denoise_passes: 2u32` → `spp: 20u32, denoise_passes: 4u32` in `Trace3D`
Then render with `--size 1920x1080 --scale 1 --no-verify` (or `--size 1280x720`).

---

## Bloodshot 3D Gotchas Learned

- `Camera3D.photograph(eye, aim, dist, sensor_height, focal, fstop)` — the 4th arg (`sensor_height`) **must** be non-zero (use `0.24`).
- `Mesh3D.slab_segs(size, r, segs)` and `Mesh3D.cylinder(r, h, segs, cap)` take `u64` segment counts, not `u32`.
- Scaling uses `Transform3D.scaled(x, y, z)` (not `.scale(...)`).
- `Mesh3D.cylinder` is `+Y`-aligned; apply `.pitch(std.f32.PI * 0.5)` to lay it along Z.
- Bloodshot MetalRT rendering needs GPU/Metal access outside strict sandboxes; keep file editing and Python audio synthesis sandboxed.
