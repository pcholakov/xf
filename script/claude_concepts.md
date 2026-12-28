# Three motion studies for `xf`

**Build Study 1, "Straight Light", first.** It covers the writes and compaction Pavel asked to see, and it tests the riskiest part of the visual language. I based feasibility on the brief's list of Bloodshot primitives, not on its source. Triangle counts are my estimates.

**Fix in the brief:** the compaction labels are swapped. `flush → L1, L2 → L3, L4 → L5` moves *even* levels into *odd* ones, and the second half moves odd into even. The scripts below use the corrected order.

**Shared visual rules**
- **Copper** is new data, and it cools to **graphite** as it ages.
- **Touching its own shadow** means durable or published. **Hovering** means not yet.
- White light only. Red never appears, and failure is shown by light going out.

---

## Study 1: Straight Light (15 s)

**Metaphor:** A music-box comb where each record is a metal blade and its key is its height, so unsorted data shatters a reflection and sorted data pulls it into one unbroken line.

### Camera, materials, light
- **Set:** four long basalt trays (`L1`–`L4`) step down and away from camera, each longer than the last. A brass camshaft with a ratchet wheel runs along the side.
- **Camera:** starts as a macro at blade height with very shallow focus. It then makes one continuous crane up and back to a three-quarter view down the terraces.
- **Light:** one long, narrow strip softbox parallel to the trays, a dim cool rim light, and a near-black cyclorama.
- **Wow shot:** scattered glints snap into a single blade of light running the length of the tray.

### Choreography
At 120 BPM, an 8-second cycle is 16 beats, so the real `1/16` flush lands on exactly **one beat**. The film can keep the engine's true proportions.

| Time | What we see | Contact sound |
|---|---|---|
| 0.0–4.0 | Copper blades drop into the front tray in arrival order, a jagged skyline with broken glints. **Each landing kicks the ratchet one tooth.** | Tick per blade, accelerating |
| 4.0 | Tray full. A brass bar closes across it, and an empty tray is already catching the next blades. | Heavy latch |
| 4.0–4.5 | The blades slide past each other into a ramp, and the glints fuse into one line. | Rising zip, then *click* at 4.5 |
| 4.5–6.5 | Two folds run at once: copper into L1, and a section of L2 into L3. Blades interleave on carriages **hovering** above their trays. | Two soft interlocking rhythms |
| 6.5–7.5 | **The blades stop falling, and the whole machine stops with them.** One blade lands and everything resumes. | Silence, then one tick |
| 7.5–9.0 | The folds finish. Where two blades match in height, the older one drops out through the tray. | Small falling *tink* |
| 9.0 | Halfway cam lobe: both carriages seat together, and their shadows meet them. | Deep double *thunk* |
| 9.0–13.0 | The partners swap: a section of L1 folds into L2, and one of L3 into L4. New blades keep falling in front. | The same rhythm, answered |
| 13.0 | Cycle end: everything seats at once. | Biggest *thunk* |
| 13.0–15.0 | Hold on four straight lines of light receding into the dark as the next tray fills. | Ticks continue, chord resolves |

### Voiceover (32 words)
> "Writes arrive in log order. Sorting makes the light run straight. No clock drives this machine, only the log. Even levels fold, then odd. Work comes due, gets done, and lands together."

**On-screen text:** none, or `L1` to `L4` engraved in the trays.

### Feasibility
- About 700 instances of one beveled blade (roughly 100 triangles each), plus slabs, one lathed cam and one extruded ratchet. There is no glass and no volumetrics.
- **Main risk:** the reflection only breaks up if the camera angle, blade depth and strip width are tuned together.

### Truth check
- Only *sections* of L1–L3 move, because the planner picks groups of tables.
- The freeze shows the store without a helper thread. A helper could keep working, but its output would still appear only at the boundary.
- Level growth is visually compressed.
- The paper doesn't say whether the memtable is already ordered in memory. If it is, blades should sort as they land.

---

## Study 2: 256 Shutters (16 s)

**Metaphor:** Three machines each set a 16 × 16 plate of shutters, one per bit of the 32-byte root, and a single beam gets through only where all three agree.

### Camera, materials, light
- **Set:** three identical graphite cradles sit side by side, each feeding a blackened-steel shutter plate on a shared brass optical rail.
- **Camera:** tracks slowly across the cradles, then swings 90° to look **straight down the rail** as three plates collapse into one.
- **Light:** low and cool during the build. Then one hard white source fires down the rail onto a pale plaster wall.
- **Wow shot:** a constellation of about 128 sharp points appears on the wall.

### Choreography

| Time | What we see | Contact sound |
|---|---|---|
| 0–5 | The same copper slabs load at three tempos: rapid, slow, and one that **goes dark mid-move**. | Three clashing rhythms |
| 5–7 | The dark machine wakes. Its half-placed slab is cleared away, and it replays from its last seated slab. | Power-up hum, then clacks |
| 7–8.5 | Each machine finishes in its own time, and its shutters ripple into position. | Three flip-dot clatters |
| 8.5–10 | The plates glide together while the camera swings onto the axis. | Rail glide, three *clicks* |
| 10 | The beam fires, and the full constellation hits the wall. | Bright struck chord |
| 12 | In the middle cradle, one tiny blade moves by a single notch. | One small *tick* |
| 12.3 | That plate reshuffles completely, and **about half the points go out**. | Clatter, chord collapses |
| 14–16 | The blade returns, the shutters flip back, and the constellation is whole. | Chord restored |

### Voiceover (29 words)
> "Three machines. One is fast, one is slow, one dies and replays. Same log, same tables, same thirty-two bytes. Change a single byte, and half the light goes out."

**On-screen text:** `0x9f4a`, whispered on the wall for one second. The shutters should show a real root whose first bytes match it.

### Feasibility
- 768 shutter instances, three extruded plates with holes, and a few dozen slabs.
- Keep glass out of the beam so the points come from direct light, not noisy caustics. Add any visible beam in the 2D compositor.
- **Main risk:** hole size against source size, which decides whether the points stay crisp.

### Truth check
A changed byte gives an unrelated hash, so roughly half of the open positions still line up. The half-dark wall is what the maths predicts.

---

## Study 3: The Gap (16 s)

**Metaphor:** Seen from above, a slab looks perfectly set in stone, but at table height you can see light underneath it.

### Camera, materials, light
- **Set:** a honed basalt bench with machined pockets, copper slabs, a brass pointer (the manifest) aimed at the current root, and a sliding durable marker.
- **Camera:** opens locked directly overhead, almost graphic. It then **drops in one move to bench level**, and the drop reveals the lie.
- **Light:** soft overhead silk that hides depth, with a low backlight that only matters once the camera is down.
- **Wow shot:** a razor-thin line of light under a slab we all believed was seated.

### Choreography

| Time | What we see | Contact sound |
|---|---|---|
| 0–2.5 | Overhead: a slab seats, the pointer swings to it, and *then* the marker advances. | *Thunk*, *click*, *tick* |
| 2.5–4.5 | A second slab descends. From above it looks identical. | A *thunk* with no low end |
| 4.5–7 | The camera falls to bench level and finds the gap. The pointer has not moved. | Sound thins to a high tone |
| 7–8 | A brass bolt shoots across the press and locks it. The press never tries again. | Hard metallic bolt |
| 8–9.5 | Blackout. The lights return, and the hovering slab is **gone**. The older slab still stands. | Silence, then relay click |
| 9.5–11 | The pointer lifts and is firmly pressed home again on the old root. | Firm *click* |
| 11–14 | Blades replay from the marker and build the same slab, which seats with no gap. | Ticks, then a full *thunk* |
| 14–16 | The pointer swings and the marker advances. The camera holds on the slab touching its own shadow. | *Click*, *tick*, resolved chord |

### Voiceover (33 words)
> "From above, it looks saved. It isn't. The disk failed, and the cache forgot. So xf never asks twice. It stops, reopens what truly landed, and replays the log to the same root."

**On-screen text:** `EIO`, engraved on the bolt.

### Feasibility
- This is the lightest scene: slabs, a pocketed bench, one lathed pointer and one bolt.
- **Main risk:** the gap must be invisible from overhead and obvious from the side. Tune its height and the backlight together.

### Truth check
- Renames and directory syncs are folded into the seating action.
- I left out full-disk recovery because it would crowd the reveal. It could be a short follow-up: a blank ingot is ejected from a completely full bench to make room for the pointer.

---

## First build: Study 1, "Straight Light"

- **It answers the request directly.** Pavel named writes and compaction as the example.
- **It explains without words.** Viewers can see "sorted" before anyone defines it.
- **It carries the least obvious idea.** When the records stop, the machine stops, so the log is visibly the clock.
- **It is reusable.** The blades, slabs, colours and hover-then-seat rule carry into the other two studies.

**Build order for today**
1. **Two stills:** the same 48 blades, unsorted and sorted. If the difference isn't obvious within a second with no caption, fix the light and lens before animating.
2. **Grey animatic:** the full 15 seconds with ticks and thunks only. Check that the freeze at 6.5 s and the seating at 9.0 s and 13.0 s read clearly.
3. **Hero frames:** 4.5 s, 9.0 s and 14.0 s at final quality, to settle noise and materials.
4. **Full 1080p30 render**, then voiceover and score.

**If time runs short,** cut the duplicate-blade beat first, then L4's detail. Keep the freeze and the straight line of light.

**Test with Pavel:** play it once, muted, and ask what happened. It works if the answer includes "it got sorted", "the levels took turns" and "it stopped when the writes stopped".
