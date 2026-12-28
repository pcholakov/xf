#!/usr/bin/env python3
"""
Generate the complete 162.0s 48kHz stereo Dark Synthwave / Drill-&-Bass master bed
for `xf` v0.0.1 Flagship Launch Video v4 (`launch_v4_bed.wav`).

Timeline & Dynamics (D Phrygian / D Minor):
  Act 1 (  0.00 -  33.50s, 148 BPM):
    0.00 -  19.80s: Tense pulsing dark analog bass + off-kilter clock/hat ticks (conventional chaos)
   19.80 -  33.50s: Smash cut! Tight locked 148 BPM horological groove + lush Reese bass + warm shimmer
  Act 2 ( 33.50 -  57.50s, 148 BPM):
   33.50 -  57.50s: Sleek minimal industrial pulse + sharp accent hits at 33.5s (No WAL), 43.8s (No Clock), 51.0s (No Knobs)
  Act 3 ( 57.50 -  80.50s, 148 BPM):
   57.50 -  69.00s: Crisp horological drill-&-bass escapement groove
   69.00 -  73.40s: DEAD SILENCE during the log-pause freeze!
   73.50 -  80.50s: Crisp punchy slam back in as incoming blade lands and side-carriage glides!
  Act 4 ( 80.50 - 113.50s, 148 BPM):
   80.50 -  86.50s: Driving dark synthwave Crash Vault groove
   86.50 -  89.65s: Heavy EIO sub-drop + ominous locked-store pulse & glitch hats
   89.65 -  90.20s: Dramatic tape-stop pitch wind-down (POWER CUT!)
   90.20 -  91.80s: DEAD SILENCE while PAGE CACHE is wiped dark!
   92.00 -  97.50s: Punchy replay drop back in from EXTERNAL LOG!
   97.50 - 113.50s: Brisk horological shutter pulse -> luminous chord at 104.2s -> 1-byte glitch at 107.4s -> snap whole + riser at 111.2..113.5s!
  Act 5 (113.50 - 145.50s, 150 BPM):
  113.50 - 129.00s: HARD 150 BPM DARK SYNTHWAVE / CHOPPED DRILL-&-BASS DROP!
                    Heavier detuned Reese sub-bass, aggressive syncopated snare/ghost-hat rolls, dark arp pulse!
  129.00 - 145.50s: Sleek driving 150 BPM dark synthwave groove over the angled 3D benchmark plinth!
  Act 6 (145.50 - 162.00s):
  145.50 - 153.75s: Smooth filter-down atmospheric dark synthwave outro
  153.80 - 155.20s: NEAR-SILENT 1.4s drop for the dripping crimson `written in BLOOD` gag!
  155.20 - 160.90s: Soft resolving D-minor/major-9 pad fading cleanly before the final watch tick at 161.6s!
"""

import math
import os
import wave
import numpy as np

SR = 48000
DUR = 162.0
N = int(round(DUR * SR))

OUT_PATH = "/Users/pavel/.gemini/antigravity/brain/77972f10-b161-4e15-a35a-55932ae28128/scratch/xf-video/launch_v4_bed.wav"


def midi_to_hz(m: float) -> float:
    return 440.0 * (2.0 ** ((m - 69.0) / 12.0))


def lp_filter(x: np.ndarray, cutoff_hz: float) -> np.ndarray:
    freqs = np.fft.rfftfreq(len(x), 1.0 / SR)
    spec = np.fft.rfft(x)
    h = 1.0 / np.sqrt(1.0 + (freqs / max(20.0, cutoff_hz)) ** 4)
    return np.fft.irfft(spec * h, n=len(x))


def hp_filter(x: np.ndarray, cutoff_hz: float) -> np.ndarray:
    freqs = np.fft.rfftfreq(len(x), 1.0 / SR)
    spec = np.fft.rfft(x)
    h = 1.0 / np.sqrt(1.0 + (max(20.0, cutoff_hz) / np.maximum(freqs, 1.0)) ** 4)
    h[0] = 0.0
    return np.fft.irfft(spec * h, n=len(x))


def bp_filter(x: np.ndarray, lo_hz: float, hi_hz: float) -> np.ndarray:
    return hp_filter(lp_filter(x, hi_hz), lo_hz)


def add_at(buf_l: np.ndarray, buf_r: np.ndarray, t0: float, sig: np.ndarray, gain: float = 1.0, pan: float = 0.0):
    i0 = int(round(t0 * SR))
    if i0 >= N or i0 + len(sig) <= 0:
        return
    src_start = max(0, -i0)
    dst_start = max(0, i0)
    length = min(len(sig) - src_start, N - dst_start)
    if length <= 0:
        return
    pan = max(-1.0, min(1.0, pan))
    gl = gain * math.cos((pan + 1.0) * math.pi * 0.25)
    gr = gain * math.sin((pan + 1.0) * math.pi * 0.25)
    seg = sig[src_start:src_start + length]
    buf_l[dst_start:dst_start + length] += seg * gl
    buf_r[dst_start:dst_start + length] += seg * gr


def add_stereo_at(buf_l: np.ndarray, buf_r: np.ndarray, t0: float, sig_l: np.ndarray, sig_r: np.ndarray, gain: float = 1.0):
    i0 = int(round(t0 * SR))
    if i0 >= N or i0 + len(sig_l) <= 0:
        return
    src_start = max(0, -i0)
    dst_start = max(0, i0)
    length = min(len(sig_l) - src_start, N - dst_start)
    if length <= 0:
        return
    buf_l[dst_start:dst_start + length] += sig_l[src_start:src_start + length] * gain
    buf_r[dst_start:dst_start + length] += sig_r[src_start:src_start + length] * gain


def make_kick(dur: float = 0.28, pitch_hi: float = 148.0, pitch_lo: float = 41.0, drive: float = 2.2) -> np.ndarray:
    n = int(dur * SR)
    t = np.arange(n) / SR
    freq = pitch_lo + (pitch_hi - pitch_lo) * np.exp(-t * 36.0)
    phase = 2.0 * np.pi * np.cumsum(freq) / SR
    body = np.sin(phase) * np.exp(-t * 10.5)
    click = np.sin(2.0 * np.pi * 1850.0 * t) * np.exp(-t * 210.0) * 0.35
    sig = np.tanh((body + click) * drive) / math.tanh(drive)
    env = np.minimum(1.0, t / 0.0015) * np.minimum(1.0, (dur - t) / 0.015)
    return sig * env


def make_snare(rng: np.random.Generator, dur: float = 0.16, pitch: float = 225.0, snappy: float = 1.0) -> np.ndarray:
    n = int(dur * SR)
    t = np.arange(n) / SR
    tone = np.sin(2.0 * np.pi * (pitch + 95.0 * np.exp(-t * 55.0)) * t) * np.exp(-t * 24.0) * 0.55
    noise = rng.standard_normal(n)
    noise = bp_filter(noise, 1100.0, 9500.0) * np.exp(-t * (17.0 / max(0.3, snappy))) * 0.85
    sig = np.tanh((tone + noise) * 1.9) * 0.85
    env = np.minimum(1.0, t / 0.001) * np.minimum(1.0, (dur - t) / 0.01)
    return sig * env


def make_hat(rng: np.random.Generator, dur: float = 0.055, open_hat: bool = False) -> np.ndarray:
    if open_hat:
        dur = 0.19
    n = int(dur * SR)
    t = np.arange(n) / SR
    metal = (
        np.sin(2.0 * np.pi * 6340.0 * t)
        + np.sin(2.0 * np.pi * 8720.0 * t)
        + np.sin(2.0 * np.pi * 11210.0 * t)
    ) * 0.14
    noise = hp_filter(rng.standard_normal(n), 6800.0) * 0.85
    decay = 15.0 if open_hat else 68.0
    env = np.minimum(1.0, t / 0.0008) * np.exp(-t * decay)
    return (noise + metal) * env


def make_rim_tick(freq: float = 1420.0) -> np.ndarray:
    dur = 0.032
    n = int(dur * SR)
    t = np.arange(n) / SR
    sig = (np.sin(2.0 * np.pi * freq * t) + 0.5 * np.sin(2.0 * np.pi * freq * 2.31 * t)) * np.exp(-t * 145.0)
    env = np.minimum(1.0, t / 0.0005) * np.minimum(1.0, (dur - t) / 0.004)
    return sig * env * 0.65


def make_reese_note(freq: float, dur: float, cutoff: float = 520.0, grit: float = 2.6, glide_from: float = 0.0) -> tuple[np.ndarray, np.ndarray]:
    n = max(1, int(dur * SR))
    t = np.arange(n) / SR
    if glide_from > 0.0:
        f_inst = freq + (glide_from - freq) * np.exp(-t * 24.0)
    else:
        f_inst = np.full(n, freq)

    def saw_from_f(f_arr, detune_ratio, ph0):
        ph = (ph0 + np.cumsum(f_arr * detune_ratio) / SR) % 1.0
        return 2.0 * ph - 1.0

    s1 = saw_from_f(f_inst, 0.991, 0.0)
    s2 = saw_from_f(f_inst, 1.009, 0.37)
    s3 = saw_from_f(f_inst, 2.003, 0.71) * 0.35
    sub = np.sin(2.0 * np.pi * np.cumsum(f_inst) / SR)

    raw_l = 0.50 * s1 + 0.35 * s2 + 0.30 * s3
    raw_r = 0.35 * s1 + 0.50 * s2 + 0.30 * s3

    mid_l = lp_filter(np.tanh(raw_l * grit), cutoff)
    mid_r = lp_filter(np.tanh(raw_r * grit), cutoff)

    env = np.minimum(1.0, t / 0.008) * np.minimum(1.0, (dur - t) / 0.030)
    out_l = (mid_l * 0.58 + sub * 0.55) * env
    out_r = (mid_r * 0.58 + sub * 0.55) * env
    return out_l, out_r


def make_arp_pluck(freq: float, dur: float = 0.14, cutoff: float = 3100.0) -> np.ndarray:
    n = int(dur * SR)
    t = np.arange(n) / SR
    ph1 = (freq * t) % 1.0
    ph2 = (freq * 1.004 * t + 0.25) % 1.0
    saw = (2.0 * ph1 - 1.0) * 0.55 + (2.0 * ph2 - 1.0) * 0.45
    env = np.minimum(1.0, t / 0.002) * np.exp(-t * 17.0)
    sig = lp_filter(saw * env, cutoff)
    return hp_filter(sig, 260.0)


def make_sub_drop(dur: float = 1.45, f0: float = 96.0, f1: float = 28.0) -> np.ndarray:
    n = int(dur * SR)
    t = np.arange(n) / SR
    freq = f1 + (f0 - f1) * np.exp(-t * 4.5)
    ph = 2.0 * np.pi * np.cumsum(freq) / SR
    sig = np.tanh(np.sin(ph) * 2.4) * np.exp(-t * 2.0)
    env = np.minimum(1.0, t / 0.003) * np.minimum(1.0, (dur - t) / 0.08)
    return sig * env


def make_pad_chord(midi_notes: list[float], dur: float, cutoff: float = 1250.0, decay: float = 0.55) -> tuple[np.ndarray, np.ndarray]:
    n = int(dur * SR)
    t = np.arange(n) / SR
    l = np.zeros(n)
    r = np.zeros(n)
    for idx, m in enumerate(midi_notes):
        f = midi_to_hz(m)
        s1 = 2.0 * ((f * 0.996 * t + idx * 0.13) % 1.0) - 1.0
        s2 = 2.0 * ((f * 1.004 * t + idx * 0.29) % 1.0) - 1.0
        pan = -0.58 + (idx / max(1, len(midi_notes) - 1)) * 1.16
        gl = math.cos((pan + 1.0) * math.pi * 0.25)
        gr = math.sin((pan + 1.0) * math.pi * 0.25)
        voice = (s1 + s2) * 0.5
        l += voice * gl
        r += voice * gr
    l = lp_filter(l / len(midi_notes), cutoff)
    r = lp_filter(r / len(midi_notes), cutoff)
    env = np.minimum(1.0, t / 0.28) * np.exp(-t * decay) * np.minimum(1.0, (dur - t) / 0.35)
    return l * env, r * env


def make_riser(rng: np.random.Generator, dur: float = 2.2) -> tuple[np.ndarray, np.ndarray]:
    n = int(dur * SR)
    t = np.arange(n) / SR
    u = t / dur
    freq = 110.0 * (2.0 ** (u * 3.0))
    ph = 2.0 * np.pi * np.cumsum(freq) / SR
    tone = np.tanh(np.sin(ph) * 1.8) * (u ** 1.8) * 0.35
    noise = bp_filter(rng.standard_normal(n), 800.0, 7500.0) * (u ** 2.2) * 0.40
    env = np.minimum(1.0, (dur - t) / 0.02)
    return (tone + noise) * env, (tone - noise * 0.85) * env


def main():
    rng = np.random.default_rng(20261227)
    L = np.zeros(N, dtype=np.float64)
    R = np.zeros(N, dtype=np.float64)

    kick = make_kick()
    kick_heavy = make_kick(dur=0.34, pitch_hi=170.0, pitch_lo=36.0, drive=2.9)
    snare_main = make_snare(rng, dur=0.17, pitch=230.0, snappy=1.15)
    snare_ghost = make_snare(rng, dur=0.085, pitch=265.0, snappy=0.65)
    hat_c = make_hat(rng, open_hat=False)
    hat_o = make_hat(rng, open_hat=True)
    tick_hi = make_rim_tick(1680.0)
    tick_lo = make_rim_tick(1120.0)

    STEP148 = (60.0 / 148.0) / 4.0  # ~0.10135s
    BAR148 = 16.0 * STEP148         # ~1.6216s
    STEP150 = (60.0 / 150.0) / 4.0  # 0.10000s
    BAR150 = 16.0 * STEP150         # 1.6000s

    def render_groove_bar(t_bar: float, step: float, style: str = "pulse", gain_scale: float = 1.0):
        """Styles: 'chaos', 'pulse', 'minimal', 'drill', 'drill_hard', 'synthwave', 'glitch'"""
        if style == "chaos":
            # Out-of-sync jittery conventional-engine ticks + moody sub-kick
            add_at(L, R, t_bar + 0 * step, kick, gain=0.42 * gain_scale)
            add_at(L, R, t_bar + 9.4 * step, kick, gain=0.34 * gain_scale)
            for s in [2, 5, 7, 11, 14]:
                jit = (0.015 if (s % 2 == 0) else -0.018)
                add_at(L, R, t_bar + s * step + jit, tick_lo if s % 3 == 0 else hat_c, gain=0.15 * gain_scale, pan=-0.35 if s % 2 == 0 else 0.35)
        elif style == "minimal":
            # Tight horological precision pulse (Act 2 & Act 4 shutters)
            for s in [0, 10]:
                add_at(L, R, t_bar + s * step, kick, gain=0.46 * gain_scale)
            for s in [4, 12]:
                add_at(L, R, t_bar + s * step, tick_hi, gain=0.22 * gain_scale, pan=0.06)
                add_at(L, R, t_bar + s * step, snare_ghost, gain=0.16 * gain_scale, pan=-0.06)
            for s in range(0, 16, 2):
                g = (0.16 if s % 4 == 2 else 0.10) * gain_scale
                add_at(L, R, t_bar + s * step, hat_c, gain=g, pan=0.22 if s % 4 == 0 else -0.22)
        elif style == "pulse":
            # Locked horological drive (Act 1 payoff, Act 3 escapement, Act 4 vault)
            for s in [0, 7, 10]:
                add_at(L, R, t_bar + s * step, kick, gain=(0.56 if s == 0 else 0.44) * gain_scale)
            for s in [4, 12]:
                add_at(L, R, t_bar + s * step, snare_main, gain=0.36 * gain_scale, pan=0.04)
            for s, g, p in [(6, 0.14, -0.18), (9, 0.16, 0.18), (15, 0.20, -0.10)]:
                add_at(L, R, t_bar + s * step, snare_ghost, gain=g * gain_scale, pan=p)
            for s in range(0, 16, 2):
                g = (0.19 if s % 4 == 2 else 0.11) * gain_scale
                add_at(L, R, t_bar + s * step, hat_c, gain=g, pan=0.24 if s % 4 == 0 else -0.24)
        elif style == "glitch":
            add_at(L, R, t_bar + 0 * step, kick_heavy, gain=0.64 * gain_scale)
            add_at(L, R, t_bar + 8 * step, snare_main, gain=0.44 * gain_scale)
            for sub in range(5):
                add_at(L, R, t_bar + (10.0 + sub * 0.35) * step, hat_c, gain=0.22 * gain_scale, pan=-0.4 + sub * 0.2)
        elif style == "drill":
            for s in [0, 7, 10, 14]:
                add_at(L, R, t_bar + s * step, kick_heavy if s == 0 else kick, gain=(0.70 if s == 0 else 0.54) * gain_scale)
            for s in [4, 12]:
                add_at(L, R, t_bar + s * step, snare_main, gain=0.50 * gain_scale, pan=0.05)
            for s, g, p in [(6, 0.22, -0.22), (9, 0.26, 0.24), (15, 0.28, -0.14)]:
                add_at(L, R, t_bar + s * step, snare_ghost, gain=g * gain_scale, pan=p)
            for s in range(16):
                g = (0.22 if s % 4 == 2 else 0.13) * gain_scale
                add_at(L, R, t_bar + s * step, hat_o if s == 14 else hat_c, gain=g, pan=0.25 if s % 2 == 0 else -0.25)
        elif style == "drill_hard":
            # Full Act 5 150 BPM chopped drill-&-bass!
            for s in [0, 3, 7, 10, 14]:
                add_at(L, R, t_bar + s * step, kick_heavy if s in (0, 10) else kick, gain=(0.78 if s == 0 else 0.56) * gain_scale)
            for s in [4, 12]:
                add_at(L, R, t_bar + s * step, snare_main, gain=0.58 * gain_scale, pan=0.04)
            for s, g, p in [(2, 0.18, 0.25), (6, 0.26, -0.25), (9, 0.30, 0.28), (11, 0.22, -0.18), (15, 0.34, -0.15)]:
                add_at(L, R, t_bar + s * step, snare_ghost, gain=g * gain_scale, pan=p)
            for s in range(16):
                g = (0.24 if s % 4 == 2 else 0.14) * gain_scale
                add_at(L, R, t_bar + s * step, hat_o if s in (6, 14) else hat_c, gain=g, pan=0.30 if s % 2 == 0 else -0.30)
            # Signature 1/32nd chopped drill snare/hat ratchet at bar end!
            for sub in range(4):
                add_at(L, R, t_bar + (13.0 + sub * 0.5) * step, snare_ghost, gain=(0.20 + sub * 0.045) * gain_scale, pan=-0.38 + sub * 0.25)
        elif style == "synthwave":
            # Sleek driving 150 BPM dark synthwave over 3D benchmark plinth
            for s in [0, 4, 8, 12]:
                add_at(L, R, t_bar + s * step, kick_heavy if s in (0, 8) else kick, gain=0.66 * gain_scale)
            for s in [4, 12]:
                add_at(L, R, t_bar + s * step, snare_main, gain=0.46 * gain_scale, pan=0.0)
            for s in range(16):
                g = (0.20 if s % 4 == 2 else 0.11) * gain_scale
                add_at(L, R, t_bar + s * step, hat_o if s == 14 else hat_c, gain=g, pan=0.22 if s % 2 == 0 else -0.22)
            for s in [10, 15]:
                add_at(L, R, t_bar + s * step, snare_ghost, gain=0.18 * gain_scale, pan=-0.20 if s == 10 else 0.20)

    def render_bass_seq(t_start: float, t_end: float, bar_len: float, notes: list[int], cutoff: float, grit: float, gain: float):
        t = t_start
        idx = 0
        prev = 0
        while t < t_end - 0.15:
            d = min(bar_len * 0.96, t_end - t)
            m = notes[idx % len(notes)]
            bl, br = make_reese_note(midi_to_hz(m), d, cutoff=cutoff, grit=grit, glide_from=midi_to_hz(prev) if prev else 0.0)
            add_stereo_at(L, R, t, bl, br, gain=gain)
            prev = m
            t += bar_len
            idx += 1

    def render_arp(t_start: float, t_end: float, step: float, notes: list[int], gain: float, cutoff: float = 3000.0):
        t = t_start
        idx = 0
        while t < t_end - 0.05:
            m = notes[idx % len(notes)]
            pl = make_arp_pluck(midi_to_hz(m), min(0.14, step * 1.35), cutoff=cutoff)
            pan = -0.52 if idx % 2 == 0 else 0.52
            add_at(L, R, t, pl, gain=gain, pan=pan)
            t += step
            idx += 1

    # =========================================================================
    # ACT 1 (0.00 - 33.50s): CHAOS COLD OPEN -> SMASH CUT TO EXACT FOREST (19.8s)
    # =========================================================================
    # 0.00 - 19.65s: Dark tense analog bass + off-kilter clock ticks
    render_bass_seq(0.00, 19.55, BAR148 * 2.0, [26, 27, 26, 29, 27, 26], cutoff=410.0, grit=2.5, gain=0.46)
    t_c = 0.0
    while t_c < 19.20:
        render_groove_bar(t_c, STEP148, "chaos", gain_scale=0.82)
        t_c += BAR148

    # Subtle smash-cut impact into 19.80s (Three Horological Cradles!)
    add_at(L, R, 19.80, kick_heavy, gain=0.80)
    add_at(L, R, 19.80, make_sub_drop(1.1, 88.0, 32.0), gain=0.58)
    pad_l, pad_r = make_pad_chord([50, 57, 62, 65, 69], 4.5, cutoff=1350.0, decay=0.45)
    add_stereo_at(L, R, 19.80, pad_l, pad_r, gain=0.30)

    # 19.80 - 33.50s: Locked horological groove + warm Reese + shimmer
    render_bass_seq(19.80, 33.40, BAR148, [26, 26, 29, 27, 26, 26, 33, 29], cutoff=620.0, grit=2.6, gain=0.54)
    t_c = 19.80
    while t_c < 33.10:
        render_groove_bar(t_c, STEP148, "pulse", gain_scale=0.88)
        t_c += BAR148
    render_arp(19.80, 33.30, STEP148 * 2.0, [62, 65, 69, 74, 69, 65, 70, 69], gain=0.14, cutoff=2800.0)

    # =========================================================================
    # ACT 2 (33.50 - 57.50s): WHAT WE LEFT OUT (3 MACRO ANGLES)
    # =========================================================================
    render_bass_seq(33.50, 57.40, BAR148, [26, 26, 27, 26, 29, 29, 27, 33], cutoff=520.0, grit=2.6, gain=0.50)
    t_c = 33.50
    while t_c < 57.10:
        render_groove_bar(t_c, STEP148, "minimal", gain_scale=0.92)
        t_c += BAR148
    # Sharp transition accents at 33.5s (No WAL), 43.8s (No Clock rejection), 51.0s (No Knobs)
    add_at(L, R, 33.50, kick_heavy, gain=0.72)
    add_at(L, R, 43.80, kick_heavy, gain=0.76)
    add_at(L, R, 43.80, snare_main, gain=0.48)
    add_at(L, R, 51.00, kick_heavy, gain=0.72)
    render_arp(33.50, 43.50, STEP148 * 2.0, [62, 69, 65, 69], gain=0.11, cutoff=2400.0)
    render_arp(43.80, 57.20, STEP148 * 2.0, [62, 63, 69, 70], gain=0.12, cutoff=2600.0)

    # =========================================================================
    # ACT 3 (57.50 - 80.50s): THE ESCAPEMENT + DEAD-SILENT FREEZE (69.0 - 73.4s)!
    # =========================================================================
    add_at(L, R, 57.50, kick_heavy, gain=0.74)
    render_bass_seq(57.50, 68.90, BAR148, [26, 29, 26, 27, 26, 33, 29], cutoff=640.0, grit=2.7, gain=0.54)
    t_c = 57.50
    while t_c < 68.80:
        render_groove_bar(t_c, STEP148, "pulse", gain_scale=0.92)
        t_c += BAR148
    render_arp(57.50, 68.85, STEP148, [62, 65, 69, 65, 70, 69, 65, 63], gain=0.12, cutoff=2600.0)

    # 73.50 - 80.50s: Crisp slam back in right as the copper blade lands after the freeze!
    add_at(L, R, 73.50, kick_heavy, gain=0.86)
    add_at(L, R, 73.50, snare_main, gain=0.52)
    render_bass_seq(73.50, 80.40, BAR148, [26, 29, 33, 29, 26], cutoff=720.0, grit=2.8, gain=0.58)
    t_c = 73.50
    while t_c < 80.20:
        render_groove_bar(t_c, STEP148, "drill", gain_scale=0.86)
        t_c += BAR148
    render_arp(73.50, 80.30, STEP148, [62, 69, 74, 69, 70, 74, 69, 65], gain=0.14, cutoff=2900.0)

    # =========================================================================
    # ACT 4 (80.50 - 113.50s): CRASH VAULT (R3) & 256 SHUTTERS
    # =========================================================================
    # 80.50 - 86.50s: Driving dark synthwave Crash Vault groove
    render_bass_seq(80.50, 86.45, BAR148, [26, 26, 29, 27], cutoff=660.0, grit=2.7, gain=0.56)
    t_c = 80.50
    while t_c < 86.20:
        render_groove_bar(t_c, STEP148, "pulse", gain_scale=0.90)
        t_c += BAR148
    # Mini drill ratchet riser into EIO at 86.50s
    for k in range(10):
        ts = 85.95 + k * 0.052
        add_at(L, R, ts, snare_ghost if k % 2 == 0 else hat_c, gain=0.14 + 0.025 * k, pan=-0.3 + 0.6 * (k / 9.0))

    # 86.50 - 89.65s: EIO sub-drop + locked ominous pulse
    add_at(L, R, 86.50, make_sub_drop(1.55, 105.0, 30.0), gain=0.85)
    add_at(L, R, 86.50, kick_heavy, gain=0.82)
    add_at(L, R, 86.50, snare_main, gain=0.55)
    render_bass_seq(86.80, 89.70, BAR148, [27, 26], cutoff=450.0, grit=3.0, gain=0.54)
    render_groove_bar(86.90, STEP148, "glitch", gain_scale=0.90)
    render_groove_bar(88.52, STEP148, "glitch", gain_scale=0.85)

    # 92.00 - 97.50s: Punchy drop back in on EXTERNAL LOG replay!
    add_at(L, R, 92.00, kick_heavy, gain=0.84)
    render_bass_seq(92.00, 97.40, BAR148 * 0.5, [26, 29, 33, 34, 29, 26, 26], cutoff=800.0, grit=2.8, gain=0.60)
    t_c = 92.00
    while t_c < 97.20:
        render_groove_bar(t_c, STEP148, "drill", gain_scale=0.90)
        t_c += BAR148
    render_arp(92.00, 97.30, STEP148, [62, 69, 74, 69, 70, 74, 77, 74], gain=0.16, cutoff=3100.0)

    # 97.50 - 113.50s: Study 3 (256 Shutters) -> beam ignition at 104.2s -> 1-byte nudge at 107.4s -> riser into Act 5!
    render_bass_seq(97.50, 111.50, BAR148, [26, 29, 26, 33, 26, 29, 27, 26, 26], cutoff=580.0, grit=2.5, gain=0.50)
    t_c = 97.50
    while t_c < 111.20:
        render_groove_bar(t_c, STEP148, "minimal", gain_scale=0.92)
        t_c += BAR148
    # Optical constellation chord at 104.2s!
    pad_l, pad_r = make_pad_chord([50, 57, 62, 69, 74], 3.1, cutoff=1650.0, decay=0.65)
    add_stereo_at(L, R, 104.20, pad_l, pad_r, gain=0.38)
    # 1-byte nudge glitch hit at 107.4s!
    add_at(L, R, 107.40, make_sub_drop(0.75, 86.0, 34.0), gain=0.68)
    pad_l, pad_r = make_pad_chord([49, 55, 61, 67], 2.5, cutoff=1150.0, decay=0.85)
    add_stereo_at(L, R, 107.42, pad_l, pad_r, gain=0.32)
    # Snap back whole at 111.2s + dramatic 2.25s riser into the 150 BPM Act 5 drop!
    pad_l, pad_r = make_pad_chord([50, 54, 57, 62, 69], 2.1, cutoff=1800.0, decay=0.70)
    add_stereo_at(L, R, 111.20, pad_l, pad_r, gain=0.34)
    rl, rr = make_riser(rng, 2.25)
    add_stereo_at(L, R, 111.20, rl, rr, gain=0.78)
    for k in range(16):
        ts = 111.90 + k * 0.095
        if ts < 113.42:
            add_at(L, R, ts, snare_ghost if k < 12 else snare_main, gain=0.18 + 0.03 * k, pan=-0.35 + 0.7 * (k / 15.0))

    # =========================================================================
    # ACT 5 (113.50 - 145.50s): 150 BPM DARK SYNTHWAVE / DRILL-&-BASS DROP!
    # =========================================================================
    add_at(L, R, 113.50, make_sub_drop(1.40, 112.0, 30.0), gain=0.92)
    add_at(L, R, 113.50, kick_heavy, gain=0.90)
    add_at(L, R, 113.50, snare_main, gain=0.58)

    # 113.50 - 129.00s: Verification Gauntlet — aggressive chopped 150 BPM drill-&-bass!
    render_bass_seq(113.50, 129.00, BAR150 * 0.5, [26, 26, 29, 27, 26, 33, 34, 29, 26, 26, 27, 29, 31, 29, 27, 26, 26, 29, 33, 29], cutoff=960.0, grit=3.2, gain=0.68)
    t_c = 113.50
    while t_c < 128.80:
        render_groove_bar(t_c, STEP150, "drill_hard", gain_scale=0.98)
        t_c += BAR150
    render_arp(113.50, 128.90, STEP150, [62, 65, 69, 74, 70, 69, 65, 63], gain=0.20, cutoff=3600.0)
    # Extra impact accents on the 4 rapid proof hits (119.5, 121.8, 124.2, 126.5)
    for t_hit in [119.50, 121.80, 124.20, 126.50]:
        add_at(L, R, t_hit, kick_heavy, gain=0.78)
        add_at(L, R, t_hit, snare_main, gain=0.45)

    # 129.00 - 145.50s: 3D Angled Benchmark Board — sleek driving 150 BPM dark synthwave!
    add_at(L, R, 129.00, kick_heavy, gain=0.82)
    render_bass_seq(129.00, 145.40, BAR150, [26, 29, 34, 33, 26, 29, 31, 33, 26, 29, 26], cutoff=760.0, grit=2.7, gain=0.60)
    t_c = 129.00
    while t_c < 145.10:
        render_groove_bar(t_c, STEP150, "synthwave", gain_scale=0.90)
        t_c += BAR150
    render_arp(129.00, 145.20, STEP150, [62, 69, 74, 69, 77, 74, 69, 65], gain=0.15, cutoff=3000.0)

    # =========================================================================
    # ACT 6 (145.50 - 162.00s): DARK SYNTHWAVE OUTRO -> BLOOD DRIP DROP -> RESOLVE
    # =========================================================================
    # 145.50 - 153.75s: Smooth atmospheric filter-down
    pad_l, pad_r = make_pad_chord([38, 50, 57, 62, 65, 69], 8.2, cutoff=980.0, decay=0.22)
    add_stereo_at(L, R, 145.50, pad_l, pad_r, gain=0.42)
    render_bass_seq(145.50, 153.60, BAR148 * 2.0, [26, 29, 26], cutoff=360.0, grit=2.0, gain=0.42)
    t_c = 145.50
    while t_c < 153.20:
        fade_g = max(0.20, 1.0 - (t_c - 145.50) / 8.5)
        render_groove_bar(t_c, STEP148, "minimal", gain_scale=0.58 * fade_g)
        t_c += BAR148

    # 155.20 - 160.90s: Warm resolving D-minor/major-9 dark synthwave pad after the BLOOD gag!
    pad_l, pad_r = make_pad_chord([38, 50, 57, 62, 66, 69, 76], 5.65, cutoff=1350.0, decay=0.42)
    add_stereo_at(L, R, 155.20, pad_l, pad_r, gain=0.44)

    # =========================================================================
    # EXACT DYNAMIC SILENCE DROPS & TAPE-STOP POWER CUT
    # =========================================================================
    def apply_window_silence(t0: float, t1: float, fade_in_s: float = 0.04, fade_out_s: float = 0.02, floor: float = 0.0):
        i0 = int(round(t0 * SR))
        i1 = int(round(t1 * SR))
        fi = max(1, int(round(fade_in_s * SR)))
        fo = max(1, int(round(fade_out_s * SR)))
        L[max(0, i0 - fi):i0] *= np.linspace(1.0, floor, fi)
        R[max(0, i0 - fi):i0] *= np.linspace(1.0, floor, fi)
        L[i0:i1] *= floor
        R[i0:i1] *= floor
        L[i1:min(N, i1 + fo)] *= np.linspace(floor, 1.0, min(N, i1 + fo) - i1)
        R[i1:min(N, i1 + fo)] *= np.linspace(floor, 1.0, min(N, i1 + fo) - i1)

    # 1. Act 3 Log-Pause Freeze: DEAD SILENCE (69.00 .. 73.40s)!
    apply_window_silence(69.00, 73.42, fade_in_s=0.05, fade_out_s=0.015, floor=0.0)

    # 2. Act 4 Tape-Stop Power Cut (89.65 .. 90.20s) -> DEAD SILENCE (90.20 .. 91.85s)!
    i_cut0 = int(round(89.65 * SR))
    i_cut1 = int(round(90.20 * SR))
    i_sil1 = int(round(91.90 * SR))
    stop_len = i_cut1 - i_cut0
    u = np.linspace(0.0, 1.0, stop_len)
    read_pos = i_cut0 + (u - 0.5 * u * u) * (stop_len * 0.72)
    idx_lo = np.clip(read_pos.astype(np.int64), 0, N - 2)
    frac = read_pos - idx_lo
    L[i_cut0:i_cut1] = (L[idx_lo] * (1.0 - frac) + L[idx_lo + 1] * frac) * (1.0 - u ** 2.2)
    R[i_cut0:i_cut1] = (R[idx_lo] * (1.0 - frac) + R[idx_lo + 1] * frac) * (1.0 - u ** 2.2)
    L[i_cut1:i_sil1] = 0.0
    R[i_cut1:i_sil1] = 0.0

    # 3. Act 6 Dripping `written in BLOOD` Gag: NEAR-SILENT 1.4s drop (153.80 .. 155.20s)!
    apply_window_silence(153.80, 155.18, fade_in_s=0.14, fade_out_s=0.12, floor=0.04)

    # Clean fade to dead silence before final watch-escapement tick at 161.6s!
    i_end_f0 = int(round(160.20 * SR))
    i_end_f1 = int(round(161.15 * SR))
    L[i_end_f0:i_end_f1] *= np.linspace(1.0, 0.0, i_end_f1 - i_end_f0)
    R[i_end_f0:i_end_f1] *= np.linspace(1.0, 0.0, i_end_f1 - i_end_f0)
    L[i_end_f1:] = 0.0
    R[i_end_f1:] = 0.0

    # =========================================================================
    # SMOOTH VOCAL-POCKET SIDECHAIN DUCKING AROUND ALL 14 BF_ISABELLA VO CLIPS
    # =========================================================================
    t_all = np.arange(N) / SR
    duck = np.ones(N, dtype=np.float64)
    vo_windows = [
        (0.40, 4.58),     # a1_hook
        (5.20, 19.63),    # a1_why
        (20.30, 32.83),   # a1_forest
        (34.00, 43.38),   # a2_wal
        (44.00, 56.90),   # a2_clock_knobs
        (58.10, 68.80),   # a3_sched
        (70.10, 73.25),   # a3_freeze
        (73.90, 80.03),   # a3_pace
        (81.00, 96.63),   # a4_crash
        (98.00, 111.78),  # a4_shutters
        (114.10, 128.63), # a5_gauntlet
        (129.50, 144.58), # a5_speed
        (146.00, 154.25), # a6_blood
        (155.20, 161.68), # a6_close
    ]
    for a, b in vo_windows:
        ramp_in = np.clip((t_all - (a - 0.09)) / 0.11, 0.0, 1.0)
        ramp_out = np.clip(((b + 0.09) - t_all) / 0.13, 0.0, 1.0)
        inside = ramp_in * ramp_out
        duck *= (1.0 - 0.36 * inside)

    L *= duck
    R *= duck

    # Bus glue & soft clip
    L = np.tanh(L * 1.12)
    R = np.tanh(R * 1.12)

    # Normalize to -1.8 dBFS peak
    peak = max(float(np.max(np.abs(L))), float(np.max(np.abs(R))), 1e-6)
    target = 10.0 ** (-1.8 / 20.0)
    L = (L / peak) * target
    R = (R / peak) * target

    stereo = np.empty((N, 2), dtype=np.int16)
    stereo[:, 0] = np.clip(np.round(L * 32767.0), -32768, 32767).astype(np.int16)
    stereo[:, 1] = np.clip(np.round(R * 32767.0), -32768, 32767).astype(np.int16)

    os.makedirs(os.path.dirname(OUT_PATH), exist_ok=True)
    with wave.open(OUT_PATH, "wb") as wf:
        wf.setnchannels(2)
        wf.setsampwidth(2)
        wf.setframerate(SR)
        wf.writeframes(stereo.tobytes())

    def window_rms_db(t0: float, t1: float) -> float:
        s0, s1 = int(t0 * SR), int(t1 * SR)
        seg_l, seg_r = L[s0:s1], R[s0:s1]
        val = float(np.sqrt(np.mean(0.5 * (seg_l * seg_l + seg_r * seg_r))))
        return -120.0 if val < 1e-6 else 20.0 * math.log10(val)

    rms_db = window_rms_db(0.0, DUR)
    pk_db = 20.0 * math.log10(max(1e-9, float(max(np.max(np.abs(L)), np.max(np.abs(R))))))
    print(f"Wrote {OUT_PATH} ({DUR:.2f}s, {SR}Hz stereo, peak={pk_db:.2f} dBFS, rms={rms_db:.2f} dBFS)")
    print(f"  Act 3 freeze (69.2-73.2s): {window_rms_db(69.2, 73.2):.1f} dBFS")
    print(f"  Act 4 power cut (90.3-91.7s): {window_rms_db(90.3, 91.7):.1f} dBFS")
    print(f"  Act 5 drop (113.5-128.5s): {window_rms_db(113.5, 128.5):.1f} dBFS")
    print(f"  Act 6 BLOOD quiet (153.9-155.1s): {window_rms_db(153.9, 155.1):.1f} dBFS")


if __name__ == "__main__":
    main()
