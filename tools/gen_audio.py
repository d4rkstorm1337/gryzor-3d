#!/usr/bin/env python3
"""Synthèse audio procédurale : musique d'action jungle + bruitages (WAV)."""
import os
import wave
import numpy as np

SR = 44100
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets", "audio")
os.makedirs(OUT, exist_ok=True)
rng = np.random.default_rng(42)


def write_wav(name, x, sr=SR):
    x = np.asarray(x, dtype=np.float64)
    if x.ndim == 1:
        x = np.stack([x, x], -1)
    x = np.clip(x, -1.0, 1.0)
    data = (x * 32767).astype("<i2")
    path = os.path.join(OUT, name)
    with wave.open(path, "wb") as w:
        w.setnchannels(data.shape[1])
        w.setsampwidth(2)
        w.setframerate(sr)
        w.writeframes(data.tobytes())
    print("audio", name, f"{len(x)/sr:.2f}s")


def tt(dur):
    return np.arange(int(dur * SR)) / SR


def midi(m):
    return 440.0 * 2 ** ((m - 69) / 12.0)


def env(n, a=0.005, d=0.1, s=0.6, r=0.05, dur=None):
    """ADSR sur n échantillons."""
    dur = n / SR if dur is None else dur
    t = np.arange(n) / SR
    e = np.zeros(n)
    ai = max(1, int(a * SR))
    di = max(1, int(d * SR))
    ri = max(1, int(r * SR))
    si = max(0, n - ai - di - ri)
    parts = []
    parts.append(np.linspace(0, 1, ai))
    if si > 0:
        parts.append(np.linspace(1, s, di) if di else np.array([s]))
        parts.append(np.full(si, s))
    else:
        parts.append(np.linspace(1, s, max(1, n - ai)))
    parts.append(np.linspace(parts[-1][-1] if len(parts[-1]) else s, 0, ri))
    e = np.concatenate(parts)[:n]
    if len(e) < n:
        e = np.pad(e, (0, n - len(e)))
    return e


def saw(freq, dur, detune=0.0, phase=0.0):
    t = tt(dur)
    f = freq * (1 + detune)
    ph = (t * f + phase) % 1.0
    return 2 * ph - 1


def square(freq, dur, duty=0.5, phase=0.0, vib=0.0):
    t = tt(dur)
    f = freq * (1 + vib * np.sin(2 * np.pi * 5.5 * t))
    ph = np.cumsum(f) / SR + phase
    return np.where((ph % 1.0) < duty, 1.0, -1.0)


def sine(freq, dur, vib=0.0, glide=None):
    t = tt(dur)
    if glide is not None:
        f = freq * (glide / freq) ** (t / dur)
    else:
        f = np.full_like(t, freq) * (1 + vib * np.sin(2 * np.pi * 5.5 * t))
    return np.sin(2 * np.pi * np.cumsum(f) / SR)


def tri(freq, dur):
    ph = (tt(dur) * freq) % 1.0
    return 4 * np.abs(ph - 0.5) - 1


def noise(dur):
    return rng.uniform(-1, 1, int(dur * SR))


def fftfilt(x, lo=None, hi=None, slope=0.25):
    n = len(x)
    if n < 8:
        return x
    X = np.fft.rfft(x)
    f = np.fft.rfftfreq(n, 1 / SR)
    g = np.ones_like(f)
    if lo:
        g *= 1 / (1 + (lo / np.maximum(f, 1e-6)) ** (2 / slope))
    if hi:
        g *= 1 / (1 + (f / hi) ** (2 / slope))
    return np.fft.irfft(X * g, n)


def mix(dst, src, at=0.0, gain=1.0, pan=0.0):
    """dst stéréo (n,2), src mono ; pan -1..1"""
    if dst.ndim == 1:
        raise ValueError
    i0 = int(at * SR)
    if i0 >= len(dst):
        return
    n = min(len(src), len(dst) - i0)
    l = np.cos((pan + 1) * np.pi / 4)
    r = np.sin((pan + 1) * np.pi / 4)
    dst[i0 : i0 + n, 0] += src[:n] * gain * l
    dst[i0 : i0 + n, 1] += src[:n] * gain * r


# ============================================================ SFX
def make_sfx():
    # tir fusil : claquement + blip descendant
    d = tt(0.11)
    x = noise(0.11) * np.exp(-d * 60) * 0.9
    x += square(520, 0.11, 0.4, vib=0) * np.exp(-d * 30) * 0.35
    x += sine(1300, 0.11, glide=260) * np.exp(-d * 38) * 0.5
    write_wav("shoot_rifle.wav", fftfilt(x, lo=260, hi=6500) * 0.85)

    d = tt(0.13)
    x = noise(0.13) * np.exp(-d * 42) * 0.8 + saw(300, 0.13) * np.exp(-d * 26) * 0.35
    x += sine(900, 0.13, glide=180) * np.exp(-d * 34) * 0.4
    write_wav("shoot_spread.wav", fftfilt(x, lo=180, hi=5200) * 0.85)

    d = tt(0.24)
    x = sine(1900, 0.24, glide=220) * np.exp(-d * 12) * 0.55
    x += saw(950, 0.24) * np.exp(-d * 16) * 0.28
    x += noise(0.24) * np.exp(-d * 30) * 0.25
    write_wav("shoot_laser.wav", fftfilt(x, lo=300, hi=8000) * 0.8)

    d = tt(0.12)
    x = square(240, 0.12, 0.35) * np.exp(-d * 22) * 0.5 + noise(0.12) * np.exp(-d * 55) * 0.5
    write_wav("enemy_shoot.wav", fftfilt(x, lo=150, hi=3500) * 0.65)

    d = tt(0.17)
    x = square(300, 0.17, 0.3) * 0.3
    f = 300 * 2 ** (d / 0.17 * 1.4)
    x = np.sign(np.sin(2 * np.pi * np.cumsum(f) / SR)) * 0.28 * np.hanning(len(d)) ** 0.5
    x += noise(0.17) * np.exp(-d * 35) * 0.12
    write_wav("jump.wav", x * 0.9)

    d = tt(0.07)
    x = noise(0.07) * np.exp(-d * 90) * 0.8 + sine(280, 0.07, glide=140) * np.exp(-d * 60) * 0.6
    write_wav("hit.wav", fftfilt(x, lo=120, hi=5000) * 0.8)

    d = tt(0.65)
    x = noise(0.65) * np.exp(-d * 7.5) * 0.9 + noise(0.65) * np.exp(-d * 26) * 0.6
    x += sine(95, 0.65, glide=34) * np.exp(-d * 6) * 0.9
    x += saw(160, 0.65) * np.exp(-d * 14) * 0.2
    write_wav("explosion.wav", np.tanh(fftfilt(x, lo=40, hi=4200) * 1.5) * 0.9)

    d = tt(0.32)
    x = sine(1400, 0.32, glide=160) * np.exp(-d * 11) * 0.4
    x += noise(0.32) * np.exp(-d * 16) * 0.55
    x += square(220, 0.32, 0.3) * np.exp(-d * 20) * 0.25
    write_wav("enemy_die.wav", fftfilt(x, lo=140, hi=5200) * 0.8)

    notes = [72, 76, 79, 84, 88]
    out = np.zeros(int(0.6 * SR) + len(notes) * 2200)
    for i, m in enumerate(notes):
        s = square(midi(m), 0.12, 0.25) * env(int(0.12 * SR), 0.004, 0.05, 0.5, 0.04) * 0.4
        s += tri(midi(m), 0.12) * env(int(0.12 * SR), 0.004, 0.05, 0.5, 0.04) * 0.25
        i0 = i * int(0.06 * SR)
        out[i0 : i0 + len(s)] += s
    write_wav("powerup.wav", fftfilt(out, hi=9000) * 0.8)

    d = tt(0.28)
    x = sine(880, 0.28, glide=1760) * np.exp(-d * 14) * 0.35 + sine(1320, 0.28, glide=2640) * np.exp(-d * 18) * 0.25
    write_wav("pod.wav", x * 0.9)

    d = tt(0.85)
    f = 420 * 2 ** (-d * 2.2)
    x = np.sign(np.sin(2 * np.pi * np.cumsum(f) / SR)) * 0.3 * np.exp(-d * 2.6)
    x += noise(0.85) * np.exp(-d * 6) * 0.35 + sine(120, 0.85, glide=40) * np.exp(-d * 4) * 0.6
    write_wav("player_die.wav", fftfilt(x, lo=60, hi=3600) * 0.85)

    d = tt(0.75)
    f = np.where((d * 3.2) % 1.0 < 0.5, 440.0, 554.0)
    x = saw(1.0, 0.75) * 0  # placeholder longueur
    ph = np.cumsum(f) / SR
    x = (2 * (ph % 1) - 1) * 0.4 * np.exp(-((d - 0.37) ** 2) / 0.07)
    write_wav("boss_alarm.wav", fftfilt(x, lo=250, hi=3000) * 0.8)

    d = tt(0.25)
    x = sine(310, 0.25) * np.exp(-d * 18) * 0.35 + sine(780, 0.25) * np.exp(-d * 22) * 0.3 + sine(1250, 0.25) * np.exp(-d * 26) * 0.22
    x += noise(0.25) * np.exp(-d * 50) * 0.45
    write_wav("boss_hit.wav", fftfilt(x, lo=180, hi=6000) * 0.8)

    # grosse explosion du boss
    out = np.zeros(int(2.0 * SR) + 4096)
    for (at, g, dur) in ((0.0, 1.0, 0.8), (0.25, 0.8, 0.7), (0.5, 0.75, 0.7), (0.8, 0.7, 0.8), (1.15, 0.8, 1.0)):
        d = tt(dur)
        x = noise(dur) * np.exp(-d * 6.5) * 0.9 + sine(90, dur, glide=28) * np.exp(-d * 5) * 0.95 + sine(180, dur, glide=55) * np.exp(-d * 9) * 0.35
        x = np.tanh(fftfilt(x, lo=35, hi=3800) * 1.5) * g
        i0 = int(at * SR)
        out[i0 : i0 + len(x)] += x[: len(out) - i0]
    write_wav("boss_die.wav", np.tanh(out * 0.8) * 0.95)

    # fanfare victoire
    seq = [(0.0, 0.16, 67, 0), (0.16, 0.16, 71, 0), (0.32, 0.16, 74, 0), (0.48, 0.32, 79, 0), (0.80, 0.16, 76, 0), (0.96, 0.16, 79, 0), (1.12, 0.16, 83, 0), (1.28, 0.7, 86, 0), (1.28, 0.7, 74, 0), (1.28, 0.7, 62, 0)]
    out = np.zeros((int(2.8 * SR), 2))
    for at, dur, m, _ in seq:
        s = (square(midi(m), dur, 0.4, vib=0.006) * 0.32 + saw(midi(m) * 2, dur) * 0.10 + sine(midi(m), dur, vib=0.01) * 0.3) * env(int(dur * SR), 0.008, 0.08, 0.7, 0.08)
        mix(out, s, at, 0.9, 0.0)
    for c in range(2):
        out[:, c] = fftfilt(out[:, c], hi=7000)
    write_wav("victory.wav", out * 0.85)

    # game over tristounet
    out = np.zeros(int(2.4 * SR))
    for at, dur, m in ((0.0, 0.3, 76), (0.32, 0.3, 74), (0.64, 0.3, 71), (0.96, 0.3, 67), (1.32, 0.9, 64)):
        s = (saw(midi(m), dur) * 0.22 + square(midi(m), dur, 0.45) * 0.24 + tri(midi(m), dur) * 0.2) * env(int(dur * SR), 0.01, 0.12, 0.6, 0.12)
        i0 = int(at * SR)
        out[i0 : i0 + len(s)] += s[: len(out) - i0]
    write_wav("game_over.wav", fftfilt(out, hi=3200) * 0.8)

    # pick-up vie / bonus
    notes = [79, 84, 88]
    out = np.zeros(int(0.5 * SR))
    for i, m in enumerate(notes):
        s = tri(midi(m), 0.2) * env(int(0.2 * SR), 0.005, 0.08, 0.5, 0.08) * 0.5
        i0 = i * int(0.07 * SR)
        out[i0 : i0 + len(s)] += s
    write_wav("bonus.wav", out * 0.8)


# ============================================================ MUSIQUE
def make_music():
    bpm = 134.0
    beat = 60.0 / bpm
    bars = 16
    total = bars * 4 * beat
    N = int(total * SR)
    buf = np.zeros((N, 2))
    # progression : Em, C, G, D (x4)
    roots = [40, 36, 43, 38]
    third = [3, 4, 4, 4]  # mineur / majeur
    for bar in range(bars):
        root = roots[bar % 4]
        t3 = third[bar % 4]
        t0 = bar * 4 * beat
        # ---- basse (croches)
        pat = [0, 0, 12, 0, 7, 0, 12, 10]
        for i, off in enumerate(pat):
            d = beat * 0.5
            f = midi(root - 12 + off + 12)
            s = saw(f, d * 0.92, detune=0.002) * 0.6 + square(f * 0.5, d * 0.92, 0.5) * 0.5
            s = fftfilt(s, lo=35, hi=520 + 180 * (1 if i % 2 else 0.6)) * env(len(s), 0.004, 0.07, 0.55, 0.05)
            mix(buf, s, t0 + i * d, 0.40, 0.0)
        # ---- pad (accords tenus)
        for mult, g in ((12, 0.10), (12 + t3, 0.075), (24, 0.07)):
            d = 4 * beat
            s = (saw(midi(root + mult), d, detune=0.004) + saw(midi(root + mult), d, detune=-0.005, phase=0.3)) * 0.5
            s = fftfilt(s, lo=120, hi=1400) * env(len(s), 0.25, 0.4, 0.7, 0.35)
            mix(buf, s, t0, g * 2.2, -0.4 if mult == 12 else 0.4)
        # ---- arpège 16èmes
        tones = [0, t3, 7, 12, 7, t3, 0, t3]
        seqs = [0, t3, 7, 12, 12 + t3, 24, 12 + t3, 12, 7, 12, 7, t3, 0, t3, 7, 12]
        for i in range(16):
            d = beat * 0.25
            f = midi(root + 24 + seqs[i])
            s = square(f, d * 0.8, 0.25) * 0.6 + tri(f, d * 0.8) * 0.4
            s = fftfilt(s, lo=250, hi=4600) * env(len(s), 0.003, 0.05, 0.3, 0.04)
            g = 0.085 if i % 4 else 0.12
            mix(buf, s, t0 + i * d, g, 0.35 * np.sin(i * 0.9 + bar))
        # ---- batterie
        for b in range(4):
            tb = t0 + b * beat
            if b in (0, 2) or (b == 3 and bar % 2 == 1):
                d = tt(0.20)
                k = sine(150, 0.20, glide=42) * np.exp(-d * 22) * 1.0 + noise(0.20) * np.exp(-d * 85) * 0.35
                mix(buf, fftfilt(k, hi=900) * 0.8, tb, 0.62, 0.0)
            if b in (1, 3):
                d = tt(0.19)
                sn = noise(0.19) * np.exp(-d * 24) + square(185, 0.19, 0.5) * np.exp(-d * 34) * 0.4
                sn = fftfilt(sn, lo=140, hi=6200) * 0.8
                mix(buf, sn, tb, 0.40, 0.05)
            # charley
            for h in (0.0, 0.5):
                if (b == 0 and h == 0.0) or (b == 2 and h == 0.0):
                    continue
                d = tt(0.06)
                hh = noise(0.06) * np.exp(-d * 70)
                hh = fftfilt(hh, lo=6500, hi=13000) * 0.55
                mix(buf, hh, tb + h * beat, 0.20 if h == 0.5 else 0.13, 0.25 if h else -0.2)
        # roulement de toms en fin de phrase (toutes les 8 mesures)
        if bar % 8 == 7:
            for i, m in enumerate((110, 98, 87, 74)):
                at = t0 + 3 * beat + i * beat * 0.25
                d = tt(0.16)
                tm = sine(m, 0.16, glide=m * 0.55) * np.exp(-d * 20) + noise(0.16) * np.exp(-d * 45) * 0.25
                mix(buf, fftfilt(tm, hi=1800), at, 0.42, -0.4 + i * 0.26)

    # ---- mélodie (deux phrases de 4 mesures, jouées 2x chacune avec variantes)
    A = [
        (0.0, 0.75, 76), (0.75, 0.25, 79), (1.0, 0.5, 81), (1.5, 0.5, 83), (2.0, 0.75, 81), (2.75, 0.25, 79), (3.0, 1.0, 76),
        (4.0, 0.5, 74), (4.5, 0.5, 76), (5.0, 1.0, 79), (6.0, 0.5, 81), (6.5, 0.25, 79), (6.75, 0.25, 76), (7.0, 1.0, 74),
        (8.0, 0.5, 79), (8.5, 0.5, 83), (9.0, 0.5, 84), (9.5, 0.5, 83), (10.0, 1.0, 79), (11.0, 0.5, 81), (11.5, 0.5, 79),
        (12.0, 0.75, 78), (12.75, 0.25, 81), (13.0, 0.75, 78), (13.75, 0.25, 76), (14.0, 0.5, 74), (14.5, 0.5, 76), (15.0, 1.0, 76),
    ]
    B = [
        (0.0, 0.5, 79), (0.5, 0.25, 83), (0.75, 0.25, 86), (1.0, 0.75, 84), (1.75, 0.25, 83), (2.0, 0.5, 79), (2.5, 0.5, 81), (3.0, 1.0, 83),
        (4.0, 0.5, 84), (4.5, 0.5, 81), (5.0, 0.5, 79), (5.5, 0.5, 76), (6.0, 1.0, 79), (7.0, 0.5, 76), (7.5, 0.5, 74),
        (8.0, 0.75, 76), (8.75, 0.25, 79), (9.0, 0.5, 83), (9.5, 0.5, 84), (10.0, 0.75, 86), (10.75, 0.25, 84), (11.0, 0.5, 83), (11.5, 0.5, 81),
        (12.0, 0.5, 78), (12.5, 0.5, 81), (13.0, 0.5, 86), (13.5, 0.5, 84), (14.0, 0.25, 83), (14.25, 0.25, 81), (14.5, 1.5, 76),
    ]
    melody = np.zeros((N, 2))
    for cyc in range(4):
        phrase = A if cyc % 2 == 0 else B
        base = cyc * 16 * beat
        for at, dur, m in phrase:
            d = dur * beat * 0.94
            f = midi(m + (12 if (cyc >= 2 and m < 80) else 0))
            vib = 0.006
            s = saw(f, d, detune=0.0) * 0.45 + square(f, d, 0.42, vib=vib) * 0.32 + sine(f, d, vib=vib) * 0.25
            s = fftfilt(s, lo=250, hi=3800) * env(len(s), 0.012, 0.06, 0.72, 0.07)
            mix(melody, s, base + at * beat, 0.40, 0.08)
    # écho de la mélodie (croche pointée)
    dl = int(0.75 * beat * SR)
    echo = np.zeros_like(melody)
    echo[dl:] = melody[:-dl] * 0.32
    echo2 = np.zeros_like(melody)
    echo2[2 * dl :] = melody[: -2 * dl] * 0.14
    mixd = melody + echo + echo2
    buf[:, 0] += mixd[:, 0] * 0.9 + mixd[:, 1] * 0.15
    buf[:, 1] += mixd[:, 1] * 0.9 + mixd[:, 0] * 0.15

    # petite reverb à peigne sur le bus
    def comb(x, delay_s, fb=0.3):
        d = int(delay_s * SR)
        y = x.copy()
        for i in range(d, len(y), d):
            n = min(d, len(y) - i)
            y[i : i + n] += fb * y[i - d : i - d + n]
        return y

    for c in range(2):
        buf[:, c] = buf[:, c] + 0.18 * comb(buf[:, c], 0.115 + 0.013 * c, 0.35)
        buf[:, c] = fftfilt(buf[:, c], lo=30, hi=11000)
    # fondu de boucle court pour éviter le clic (12 ms)
    fade = int(0.012 * SR)
    ramp = np.linspace(0, 1, fade)[:, None]
    buf[:fade] *= ramp
    buf[-fade:] *= ramp[::-1]
    buf = np.tanh(buf * 1.15) * 0.82
    write_wav("music_jungle.wav", buf)
    return total


if __name__ == "__main__":
    make_sfx()
    d = make_music()
    print("music duration", round(d, 2))
