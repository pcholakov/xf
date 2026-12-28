#!/usr/bin/env python3
"""
Generate a 24.6s 48kHz stereo Dark Synthwave / Drill-&-Bass music bed for
Study 2 v2 ("Crash Vault: Page Cache over Disk").

Structure (148 BPM, D Phrygian / D minor):
  0.00 -  7.50s: Driving dark synthwave Reese bass + chopped drill-&-bass groove
  7.50 -  8.10s: Rapid 1/32nd drill snare + hat glitch riser into EIO fault
  8.10 - 12.10s: Heavy EIO sub-drop + ominous brooding locked-store pulse & glitch hits
 12.10 - 12.65s: Dramatic tape-stop pitch wind-down (power cut!)
 12.65 - 14.30s: Dead eerie silence while PAGE CACHE RAM is wiped dark
 14.30 - 18.20s: Cold power-up analog hum + sparse restart/cleanup ticks
 18.20 - 22.80s: Full punchy drill-&-bass + soaring dark synthwave drop for log replay!
 22.80 - 24.60s: Clean resonant D-minor/9 lock chord + smooth tail decay
"""

import math
import os
import wave
import numpy as np

SR = 48000
DUR = 24.6
N = int(round(DUR * SR))
BPM = 148.0
BEAT = 60.0 / BPM          # ~0.4054s
STEP = BEAT / 4.0          # 1/16th note ~0.10135s

OUT_PATH = "/Users/pavel/.gemini/antigravity/brain/77972f10-b161-4e15-a35a-55932ae28128/scratch/xf-video/study2_v2_bed.wav"


def midi_to_hz(m: float) -> float:
    return 440.0 * (2.0 ** ((m - 69.0) / 12.0))


def one_pole_lp(x: np.ndarray, cutoff_hz: np.ndarray) -> np.ndarray:
    """Fast vectorized-ish time-varying 1-pole lowpass via block chunks."""
    y = np.empty_like(x)
    blk = 256
    state = 0.0
    two_pi_dt = 2.0 * math.pi / SR
    for i in range(0, len(x), blk):
        end = min(i + blk, len(x))
        fc = float(np.mean(cutoff_hz[i:end]))
        a = min(0.99, max(0.001, two_pi_dt * fc / (1.0 + two_pi_dt * fc)))
        # Inner loop over 256 samples is tiny in Python? Even faster with scipy?
        # Let's use pure-numpy IIR over fixed block with exact recurrence via lfilter if scipy exists,
        # or FFT/simple exponential decay. Let's check scipy availability below!
        seg = x[i:end]
        for j in range(end - i):
            state += a * (seg[j] - state)
            y[i + j] = state
    return y


def lp_filter(x: np.ndarray, cutoff_hz: float) -> np.ndarray:
    """Zero-dependency fast FFT lowpass filter (super clean & fast)."""
    freqs = np.fft.rfftfreq(len(x), 1.0 / SR)
    spec = np.fft.rfft(x)
    # Smooth 2nd-order Butterworth magnitude rolloff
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
    # Metallic FM + high-passed crisp noise
    metal = (
        np.sin(2.0 * np.pi * 6340.0 * t)
        + np.sin(2.0 * np.pi * 8720.0 * t)
        + np.sin(2.0 * np.pi * 11210.0 * t)
    ) * 0.14
    noise = hp_filter(rng.standard_normal(n), 6800.0) * 0.85
    decay = 15.0 if open_hat else 68.0
    env = np.minimum(1.0, t / 0.0008) * np.exp(-t * decay)
    return (noise + metal) * env


def make_reese_note(freq: float, dur: float, cutoff: float = 520.0, grit: float = 2.6, glide_from: float = 0.0) -> tuple[np.ndarray, np.ndarray]:
    """Thick detuned dark synthwave / DnB Reese bass (mono sub + wide detuned mids)."""
    n = max(1, int(dur * SR))
    t = np.arange(n) / SR
    if glide_from > 0.0:
        f_inst = freq + (glide_from - freq) * np.exp(-t * 26.0)
    else:
        f_inst = np.full(n, freq)

    # 3 detuned sawtooth oscillators
    def saw_from_f(f_arr, detune_ratio, ph0):
        ph = (ph0 + np.cumsum(f_arr * detune_ratio) / SR) % 1.0
        return 2.0 * ph - 1.0

    s1 = saw_from_f(f_inst, 0.992, 0.0)
    s2 = saw_from_f(f_inst, 1.008, 0.37)
    s3 = saw_from_f(f_inst, 2.003, 0.71) * 0.35
    sub = np.sin(2.0 * np.pi * np.cumsum(f_inst) / SR)

    raw_l = 0.50 * s1 + 0.35 * s2 + 0.30 * s3
    raw_r = 0.35 * s1 + 0.50 * s2 + 0.30 * s3

    # Drive + smooth lowpass for lush dark analog warmth
    mid_l = lp_filter(np.tanh(raw_l * grit), cutoff)
    mid_r = lp_filter(np.tanh(raw_r * grit), cutoff)

    # Mono punchy sub underneath
    env = np.minimum(1.0, t / 0.006) * np.minimum(1.0, (dur - t) / 0.025)
    out_l = (mid_l * 0.58 + sub * 0.55) * env
    out_r = (mid_r * 0.58 + sub * 0.55) * env
    return out_l, out_r


def make_arp_pluck(freq: float, dur: float = 0.14) -> np.ndarray:
    n = int(dur * SR)
    t = np.arange(n) / SR
    ph1 = (freq * t) % 1.0
    ph2 = (freq * 1.004 * t + 0.25) % 1.0
    saw = (2.0 * ph1 - 1.0) * 0.55 + (2.0 * ph2 - 1.0) * 0.45
    # Crisp plucked envelope + high harmonic sparkle without harsh 2kHz VO clash
    env = np.minimum(1.0, t / 0.002) * np.exp(-t * 17.5)
    sig = lp_filter(saw * env, 3400.0)
    return hp_filter(sig, 260.0)


def make_sub_drop(dur: float = 1.45, f0: float = 92.0, f1: float = 28.0) -> np.ndarray:
    n = int(dur * SR)
    t = np.arange(n) / SR
    freq = f1 + (f0 - f1) * np.exp(-t * 4.5)
    ph = 2.0 * np.pi * np.cumsum(freq) / SR
    sig = np.tanh(np.sin(ph) * 2.4) * np.exp(-t * 2.1)
    env = np.minimum(1.0, t / 0.003) * np.minimum(1.0, (dur - t) / 0.08)
    return sig * env


def make_pad_chord(midi_notes: list[float], dur: float, cutoff: float = 1350.0) -> tuple[np.ndarray, np.ndarray]:
    n = int(dur * SR)
    t = np.arange(n) / SR
    l = np.zeros(n)
    r = np.zeros(n)
    for idx, m in enumerate(midi_notes):
        f = midi_to_hz(m)
        s1 = 2.0 * ((f * 0.996 * t + idx * 0.13) % 1.0) - 1.0
        s2 = 2.0 * ((f * 1.004 * t + idx * 0.29) % 1.0) - 1.0
        pan = -0.55 + (idx / max(1, len(midi_notes) - 1)) * 1.10
        gl = math.cos((pan + 1.0) * math.pi * 0.25)
        gr = math.sin((pan + 1.0) * math.pi * 0.25)
        voice = (s1 + s2) * 0.5
        l += voice * gl
        r += voice * gr
    l = lp_filter(l / len(midi_notes), cutoff)
    r = lp_filter(r / len(midi_notes), cutoff)
    env = np.minimum(1.0, t / 0.12) * np.exp(-t * 1.35) * np.minimum(1.0, (dur - t) / 0.25)
    return l * env, r * env


def main():
    rng = np.random.default_rng(20260402)
    L = np.zeros(N, dtype=np.float64)
    R = np.zeros(N, dtype=np.float64)

    kick = make_kick()
    kick_heavy = make_kick(dur=0.34, pitch_hi=165.0, pitch_lo=37.0, drive=2.8)
    snare_main = make_snare(rng, dur=0.17, pitch=230.0, snappy=1.15)
    snare_ghost = make_snare(rng, dur=0.085, pitch=265.0, snappy=0.65)
    hat_c = make_hat(rng, open_hat=False)
    hat_o = make_hat(rng, open_hat=True)

    # =========================================================================
    # 1. REESE SUB-BASS & DARK SYNTHWAVE PROGRESSION (D Phrygian: D1=26, Eb1=27, F1=29, G1=31, A1=33, Bb1=34)
    # =========================================================================
    # Act 1 (0.00 .. 7.50s): Driving dark synthwave Reese bass (D - D - F - Eb)
    act1_bass = [
        (0.00, 1.55, 26, 540.0, 0.0),
        (1.62, 1.55, 26, 620.0, 26),
        (3.24, 1.55, 29, 680.0, 26),
        (4.86, 1.20, 27, 720.0, 29),
        (6.08, 1.42, 33, 760.0, 27),
    ]
    for t0, d, m, fc, gf in act1_bass:
        bl, br = make_reese_note(midi_to_hz(m), d, cutoff=fc, grit=2.7, glide_from=midi_to_hz(gf) if gf else 0.0)
        i0 = int(round(t0 * SR))
        i1 = min(N, i0 + len(bl))
        L[i0:i1] += bl[:i1 - i0] * 0.62
        R[i0:i1] += br[:i1 - i0] * 0.62

    # EIO Fault Sub-Drop + Locked Ominous Bass (8.05 .. 12.15s): D1 -> Eb1 tension!
    drop = make_sub_drop(1.60, 105.0, 31.0)
    add_at(L, R, 8.05, drop, gain=0.88, pan=0.0)

    eio_bass = [
        (8.45, 1.70, 27, 460.0, 26),
        (10.20, 1.95, 26, 400.0, 27),
    ]
    for t0, d, m, fc, gf in eio_bass:
        bl, br = make_reese_note(midi_to_hz(m), d, cutoff=fc, grit=3.0, glide_from=midi_to_hz(gf))
        i0 = int(round(t0 * SR))
        i1 = min(N, i0 + len(bl))
        L[i0:i1] += bl[:i1 - i0] * 0.56
        R[i0:i1] += br[:i1 - i0] * 0.56

    # Act 4 Replay Drop (18.20 .. 22.80s): PUNCHY energetic Reese bassline!
    act4_bass = [
        (18.20, 0.78, 26, 780.0, 33),
        (19.01, 0.78, 29, 860.0, 26),
        (19.82, 0.78, 33, 920.0, 29),
        (20.63, 0.78, 34, 880.0, 33),
        (21.44, 0.78, 29, 840.0, 34),
        (22.25, 2.20, 26, 620.0, 29),
    ]
    for t0, d, m, fc, gf in act4_bass:
        bl, br = make_reese_note(midi_to_hz(m), d, cutoff=fc, grit=2.8, glide_from=midi_to_hz(gf))
        i0 = int(round(t0 * SR))
        i1 = min(N, i0 + len(bl))
        L[i0:i1] += bl[:i1 - i0] * 0.66
        R[i0:i1] += br[:i1 - i0] * 0.66

    # =========================================================================
    # 2. CHOPPED DRILL-&-BASS DRUMS (148 BPM syncopated breakbeat + ghost snares + ratchets)
    # =========================================================================
    def render_drill_bar(t_bar: float, intense: bool = False, glitch: bool = False):
        # 16 steps per bar (~1.6216s)
        # Kick pattern: classic DnB / drill syncopation (steps 0, 7, 10, optionally 14)
        k_steps = [0, 7, 10] + ([14] if intense else [])
        for s in k_steps:
            add_at(L, R, t_bar + s * STEP, kick_heavy if (intense and s == 0) else kick, gain=0.72 if s == 0 else 0.58)
        # Main punchy snare on steps 4 and 12
        for s in [4, 12]:
            add_at(L, R, t_bar + s * STEP, snare_main, gain=0.52, pan=0.04)
        # Chopped drill-&-bass ghost snares (steps 6, 9, 11, 15)
        for s, g, p in [(6, 0.22, -0.18), (9, 0.26, 0.20), (15, 0.30, -0.12)]:
            add_at(L, R, t_bar + s * STEP, snare_ghost, gain=g, pan=p)
        # Fast hi-hats + occasional 1/32nd drill ratchet!
        for s in range(16):
            if s % 2 == 0 or intense:
                g = 0.24 if (s % 4 == 2) else 0.14
                add_at(L, R, t_bar + s * STEP, hat_o if (intense and s == 14) else hat_c, gain=g, pan=0.22 if (s % 2 == 0) else -0.22)
        if intense:
            # Signature drill-&-bass 1/32nd snare/hat flurry at end of bar!
            for sub in range(4):
                add_at(L, R, t_bar + (13.0 + sub * 0.5) * STEP, snare_ghost, gain=0.18 + sub * 0.04, pan=-0.35 + sub * 0.23)
        if glitch:
            # Stuttered glitch hits during EIO fault
            for sub in range(5):
                add_at(L, R, t_bar + (8.0 + sub * 0.35) * STEP, hat_c, gain=0.26, pan=-0.4 + sub * 0.2)

    # Act 1 groove: 4 bars (0.00 .. 6.49s) + 1 intense bar into riser
    for b in range(4):
        render_drill_bar(b * 16 * STEP, intense=(b >= 2))

    # Tension bar + 1/32nd drill ratchet build into EIO slam (6.49 .. 8.05s)
    t_build = 4 * 16 * STEP
    for s in [0, 4, 8]:
        add_at(L, R, t_build + s * STEP, kick, gain=0.60)
    for k in range(16):
        ts = 7.25 + k * 0.050
        if ts < 8.04:
            add_at(L, R, ts, snare_ghost if (k % 2 == 0) else hat_c, gain=0.14 + 0.025 * k, pan=-0.35 + 0.7 * (k / 15.0))

    # EIO locked store (8.10 .. 12.10s): dark half-time heavy slam + chaotic glitch stutters
    add_at(L, R, 8.10, kick_heavy, gain=0.85)
    add_at(L, R, 8.10, snare_main, gain=0.58)
    render_drill_bar(8.60, intense=False, glitch=True)
    render_drill_bar(10.22, intense=False, glitch=True)

    # Act 4 Replay Drop (18.20 .. 22.50s): HIGH-ENERGY chopped drill-&-bass!
    add_at(L, R, 18.20, kick_heavy, gain=0.84)
    render_drill_bar(18.20, intense=True)
    render_drill_bar(18.20 + 16 * STEP, intense=True)
    # Final punchy fill into the MANIFEST home lock at 22.40s!
    t_fill = 18.20 + 32 * STEP
    for k in range(8):
        ts = t_fill + k * (STEP * 0.75)
        if ts < 22.35:
            add_at(L, R, ts, snare_ghost if k < 6 else snare_main, gain=0.25 + k * 0.04, pan=-0.3 + k * 0.08)
    add_at(L, R, 22.40, kick_heavy, gain=0.82)

    # =========================================================================
    # 3. DARK SYNTHWAVE ARPEGGIO SHIMMER (D Phrygian: D4, F4, A4, Bb4, Eb5, D5)
    # =========================================================================
    arp_notes_1 = [62, 65, 69, 65, 70, 69, 65, 63]
    arp_notes_4 = [62, 69, 74, 69, 70, 74, 77, 74]

    # Act 1 shimmer (0.00 .. 7.90s)
    t_cur = 0.0
    idx = 0
    while t_cur < 7.90:
        m = arp_notes_1[idx % len(arp_notes_1)]
        pl = make_arp_pluck(midi_to_hz(m), 0.13)
        pan = -0.55 if (idx % 2 == 0) else 0.55
        add_at(L, R, t_cur, pl, gain=0.16, pan=pan)
        t_cur += STEP
        idx += 1

    # Act 4 soaring replay shimmer (18.20 .. 22.40s)
    t_cur = 18.20
    idx = 0
    while t_cur < 22.40:
        m = arp_notes_4[idx % len(arp_notes_4)]
        pl = make_arp_pluck(midi_to_hz(m), 0.14)
        pan = -0.60 if (idx % 2 == 0) else 0.60
        add_at(L, R, t_cur, pl, gain=0.20, pan=pan)
        t_cur += STEP
        idx += 1

    # =========================================================================
    # 4. DRAMATIC TAPE-STOP POWER CUT (12.10 .. 12.65s) -> DEAD SILENCE (12.65 .. 14.30s)
    # =========================================================================
    i_cut0 = int(12.10 * SR)
    i_cut1 = int(12.68 * SR)
    i_sil1 = int(14.35 * SR)

    # Resample the slice [i_cut0 - 0.15s .. i_cut0 + 0.25s] with quadratically decelerating read head!
    stop_len = i_cut1 - i_cut0
    u = np.linspace(0.0, 1.0, stop_len)
    # Instantaneous playback speed goes from 1.0 down to 0.0 -> integral is u - 0.5*u^2
    read_pos = i_cut0 + (u - 0.5 * u * u) * (stop_len * 0.72)
    idx_lo = np.clip(read_pos.astype(np.int64), 0, N - 2)
    frac = read_pos - idx_lo
    stop_l = (L[idx_lo] * (1.0 - frac) + L[idx_lo + 1] * frac) * (1.0 - u ** 2.2)
    stop_r = (R[idx_lo] * (1.0 - frac) + R[idx_lo + 1] * frac) * (1.0 - u ** 2.2)

    L[i_cut0:i_cut1] = stop_l
    R[i_cut0:i_cut1] = stop_r
    # Pure dead silence during RAM-wiped blackout!
    L[i_cut1:i_sil1] = 0.0
    R[i_cut1:i_sil1] = 0.0

    # =========================================================================
    # 5. COLD POWER-UP HUM (14.35 .. 18.20s) + FINAL LOCK CHORD (22.40 .. 24.55s)
    # =========================================================================
    hum_dur = 3.85
    hum_n = int(hum_dur * SR)
    th = np.arange(hum_n) / SR
    hum_f = 55.0 + 18.42 * (1.0 - np.exp(-th * 1.4))  # glides smoothly up into D2=73.42Hz!
    hum_ph = 2.0 * np.pi * np.cumsum(hum_f) / SR
    hum = np.tanh(np.sin(hum_ph) * 1.5 + 0.35 * np.sin(hum_ph * 2.0)) * 0.22
    hum_env = np.minimum(1.0, th / 0.45) * np.minimum(1.0, (hum_dur - th) / 0.15)
    i_hum = int(14.35 * SR)
    L[i_hum:i_hum + hum_n] += hum * hum_env
    R[i_hum:i_hum + hum_n] += hum * hum_env

    # Sparse tension ticks during restart & torn-file sweep (16.6 .. 18.1s)
    for k in range(8):
        ts = 16.60 + k * (STEP * 1.8)
        if ts < 18.12:
            add_at(L, R, ts, hat_c, gain=0.16 + k * 0.02, pan=-0.25 if k % 2 == 0 else 0.25)

    # Final resolved D-minor-9 synthwave chord at MANIFEST lock (22.40s)!
    pad_l, pad_r = make_pad_chord([50, 57, 62, 65, 69, 76], 2.15, cutoff=1500.0)
    i_pad = int(22.40 * SR)
    i_pad_end = min(N, i_pad + len(pad_l))
    L[i_pad:i_pad_end] += pad_l[:i_pad_end - i_pad] * 0.46
    R[i_pad:i_pad_end] += pad_r[:i_pad_end - i_pad] * 0.46

    # =========================================================================
    # 6. VOCAL-POCKET GENTLE SIDECHAIN DUCKING + MASTERING (-1.5 dBFS peak)
    # =========================================================================
    # Smoothly duck music bed by ~3.5 dB during bf_isabella VO lines so voice is effortless!
    t_all = np.arange(N) / SR
    duck = np.ones(N, dtype=np.float64)
    vo_windows = [
        (0.40, 6.82),    # s2v2_a (6.325s)
        (7.85, 16.08),   # s2v2_b (8.125s)
        (16.80, 23.82),  # s2v2_c (6.925s)
    ]
    for a, b in vo_windows:
        # Smooth 80ms ramp in/out
        ramp_in = np.clip((t_all - (a - 0.08)) / 0.10, 0.0, 1.0)
        ramp_out = np.clip(((b + 0.08) - t_all) / 0.12, 0.0, 1.0)
        inside = ramp_in * ramp_out
        duck *= (1.0 - 0.34 * inside)

    L *= duck
    R *= duck

    # Gentle stereo bus glue & soft clip
    L = np.tanh(L * 1.15)
    R = np.tanh(R * 1.15)

    # Smooth fade-out last 120ms
    fade_n = int(0.12 * SR)
    fade = np.linspace(1.0, 0.0, fade_n)
    L[-fade_n:] *= fade
    R[-fade_n:] *= fade

    # Normalize to -1.5 dBFS peak
    peak = max(float(np.max(np.abs(L))), float(np.max(np.abs(R))), 1e-6)
    target = 10.0 ** (-1.5 / 20.0)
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

    rms_db = 20.0 * math.log10(max(1e-9, float(np.sqrt(np.mean(0.5 * (L * L + R * R))))))
    pk_db = 20.0 * math.log10(max(1e-9, float(max(np.max(np.abs(L)), np.max(np.abs(R))))))
    print(f"Wrote {OUT_PATH} ({DUR:.2f}s, {SR}Hz stereo, peak={pk_db:.2f} dBFS, rms={rms_db:.2f} dBFS)")


if __name__ == "__main__":
    main()
