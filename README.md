# `xf` v0.0.1 Launch Video (Orphan Branch)

Self-contained source, script, audio generators, and Bloodshot MetalRT 3D scenes for the `xf` v0.0.1 flagship launch video (~2:42, 6 acts). This is an orphan branch kept completely separate from `xf`'s `main` branch.

Start with **[HANDOFF.md](HANDOFF.md)** for full context, creative rules, Bloodshot setup, and exact render commands.

## Layout

- `HANDOFF.md` — Complete onboarding guide, locked creative decisions, Bloodshot gotchas, and build/render commands.
- `script/` — Approved v4 script (`launch_script_v4.md`), earlier v3 draft, Claude Opus & Astra script critiques, and original concept docs.
- `scenes/` — Bloodshot MetalRT 3D scenes (`xf_launch_v4.blood` is the current full 6-act flagship cut; `xf_study*.blood` are earlier standalone studies).
- `audio/` — Kokoro-82M (`bf_isabella`) TTS generator (`tts_launch_v4.py`), measured clip timings (`launch_v4_durations.json`), and procedural 148–150 BPM dark synthwave / drill-&-bass music generator (`make_launch_v4_music.py`).
- `stills/` — 6-act hero contact sheet (`launch_v4_stills.png`) from the `xf_launch_v4` concept preview.
