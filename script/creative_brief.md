# Creative Studio Brief: Purely Pictorial 3D Motion Studies for `xf`

## Why we are rethinking this
Our previous Cut D video was factually spotless, well-paced, and well-scored — **but it still felt like a recorded slide deck ("too many boxes with text")**.

Pavel's direction:
> "It's still too text heavy. It feels more like a recorded presentation than a fun video that I want to watch. Work on concepts to illustrate the key aspects of the system visually with suitable abstractions and metaphors, 3D where useful. Help the audience build intuitions and make it relatable. Too much boxes with text now. Maybe work on some shorter or localized individual concepts before you do the full video. Like I'd love to see a more pictorial representation of writes and compaction for example. Use perspective and colour and motion, all the things that video affords us. I want wow factor, not necessarily length."

## Our medium: Bloodshot (MetalRT Hardware 3D Path-Tracer + 2D Cinema Compositor)
We are NOT limited to flat 2D boxes! Bloodshot renders **physically based 3D path-traced scenes on MetalRT** at high speed, with:
- **Camera3D**: physical lens, dolly/orbit/crane/push-in camera moves, shallow depth-of-field, shutter motion blur.
- **Hard-surface & organic 3D geometry**: beveled slabs (`Mesh3D.slab_segs`), lathed vessels/rotors/dials (`lathe_profile`), extruded polygons with holes (`extrude_polygon`), cylinders/tubes/struts/cables, tori, ribbons, analytic sphere clouds (`SphereCloud3D`), CSG/SDF solids (`sdf_mesh`), moving instances (`moving_instance`), dynamic deforming meshes.
- **OpenPBR materials**: brushed brass/copper, matte obsidian/basalt, anodized steel, frosted/clear optical glass (`ior > 1`, `transmission`, `optical_shell`), ceramic glaze, glowing emissive strips/filaments (`emission`), volumetric light shafts (`Air3D`), studio cycloramas, softboxes/silks/rim lights, reflections and contact shadows.
- **Sound**: procedural 120 BPM score + foley synced to physical contacts (like Apple hardware reveals / Dieter Rams / Braun / Teenage Engineering / 3Blue1Brown).
- **Hard visual rule**: **NO SLIDE DECKS. NO PARAGRAPHS. NO BULLET LISTS. NO BOXES FULL OF TEXT.** On-screen text is strictly limited to ultra-minimal diegetic/whisper captions (at most 1–3 words or a single crisp symbol/number when essential, e.g. `L1`, `4096`, `0x9f4a`, or a single monumental 2-word punchline on a cut). Let **perspective, material, color, light, physical weight, and motion** carry 95% of the intuition, paired with crisp, evocative spoken voiceover (20–35 words per 12–18s study).

## What `xf` actually is (technical truth we MUST NOT distort)
Read `xf/docs/PAPER.md` for full truth. Core mechanisms we want to turn into unforgettable visual intuition:
1. **Deterministic Writes & Cycle-Scheduled Compaction**
   - Ordered log records arrive with increasing LSNs into an active memtable until a deterministic trigger (bytes, record count, or checkpoint record) freezes it.
   - Next cycle: `0..1/16` flushes frozen memtable into a sorted immutable table (defining the root). `1/16..1/2` compacts odd-to-even (`flush -> L1`, `L2 -> L3`, `L4 -> L5`). `1/2..1` compacts even-to-odd (`L1 -> L2`, `L3 -> L4`). No level is ever source and target in the same half!
   - Work runs in fixed logical slices (counting logical entry bytes, never compressed size). An optional helper thread can carry a `linear Loan` off the main path, and outputs snap into visibility at the exact fixed logical boundary (`PROGRESS_FLUSH` / `PROGRESS_HALF` / cycle end). If the helper falls behind, back-pressure slows incoming records smoothly — no hidden compaction debt, no burst cliff!
2. **Convergent Layout & Content-Addressed Merkle Tables**
   - Two or three replicas running at wildly different speeds (fast NVMe, slow disk, stalled/crashed + replayed) on the same log/config/operators produce **byte-identical table slabs** and land on **one identical 32-byte BLAKE3 root hash**.
   - Every table's filename is `BLAKE3(tail)` where the tail index hashes every compressed block. That single primitive gives single-block verified reads, O(1) replica comparison, incremental exports (shipping only missing slabs), and byte-verified imports.
3. **Crash Consistency, Page-Cache Amnesia & Full-Disk Recovery**
   - Linux page cache can hold dirty unsynced blocks and drop them on `EIO`, pretending they are clean.
   - `xf` writes tables -> `fsync` -> rename -> `fsync(dir)` -> writes manifest -> `fsync` -> rename -> `fsync(dir)` -> only then advances `lsn_durable`.
   - On the first `EIO` (or `EINTR` via `SyncOnce`), the linear `DiskPermit` locks shut permanently — never retrying `fsync`! On restart, `xf` reopens at `lsn_durable`, rewrites/resyncs the manifest (using a pre-allocated `reserve` file even if the disk is 100% full!), sweeps torn files, and replays from the caller's log to the exact same root.
4. **Local State Never Leaks (optional 4th vignette)**
   - Snapshots pin old immutable slabs off to the side rather than stuffing old versions inside compacted tables; S3-FIFO cache sits *above* BLAKE3 verification; bottom-only `Operators.keep` filters drop data only at the deepest tier.

## What we need from you right now
Pitch **3 standalone 12–18 second 3D pictorial motion studies** (plus an optional 4th wildcard if one hits like lightning). For each study, give:
1. **Title & Core Physical Metaphor** (one vivid sentence — think Braun/Leica industrial design, precision horology, optical benches, architectural glass/metal/light — NOT cheesy sci-fi clichés).
2. **Camera, Perspective & Lighting Direction** (exact camera move, framing, materials, color coding, shallow DoF / rim light / reflection moments that deliver genuine *wow factor*).
3. **Beat-by-Beat Visual Choreography (second by second)** — purely what the eye *sees* move, snap, collide, refract, lock, or merge, with exact physical contact instants for sound design.
4. **Spoken Voiceover Script** (25–40 words, crisp, poetic-technical, zero marketing fluff) + **Max On-Screen Text** (prove it has near-zero text!).
5. **Feasibility check in Bloodshot's 3D primitives** (beveled slabs, lathed cylinders/rings, extruded parts, glass panes/shells, emissive filaments, sphere clouds, area lights/silks — keep triangle counts and shader complexity realistic so it renders cleanly at 1080p30 on MetalRT!).

Pick your **#1 recommendation for the FIRST 15-second prototype study** we should build and render today to test the visual language with Pavel.
