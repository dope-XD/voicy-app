"""Makes the start and stop sounds: a tape deck's key going down, and coming
back up.

    python branding/sounds.py

Each is a few damped resonances (the key, the lever behind it, the case) hit by
a short burst of noise. Start is two parts, press and latch; stop is a lighter,
higher release. No recording was used.
"""
import wave
from pathlib import Path

import numpy as np

RATE = 48000
OUT = Path(__file__).parent.parent / "src-tauri" / "resources"
rng = np.random.default_rng(7)


def hit(length, modes, noise, bright):
    """One knock: `modes` are (Hz, level, decay ms); `bright` in 0..1."""
    t = np.arange(int(RATE * length)) / RATE
    out = np.zeros_like(t)
    for hz, level, ms in modes:
        out += level * np.sin(2 * np.pi * hz * t) * np.exp(-t / (ms / 1000))
    burst = rng.standard_normal(t.size)
    # A one-pole low pass sets how hard the plastic sounds.
    y, a = 0.0, bright
    for i, x in enumerate(burst):
        y += a * (x - y)
        burst[i] = y
    out += noise * burst * np.exp(-t / 0.0035)
    attack = int(RATE * 0.0006)
    out[:attack] *= np.linspace(0, 1, attack)
    return out


def place(total, *parts):
    out = np.zeros(int(RATE * total))
    for at, level, sound in parts:
        i = int(RATE * at)
        out[i : i + sound.size] += level * sound[: out.size - i]
    return out


def save(name, x, peak):
    x = x / np.abs(x).max() * peak
    x[-480:] *= np.linspace(1, 0, 480)
    pcm = (x * 32767).astype("<i2")
    with wave.open(str(OUT / name), "wb") as w:
        w.setparams((2, 2, RATE, 0, "NONE", ""))
        w.writeframes(np.repeat(pcm, 2).tobytes())


press = hit(0.12, [(168, 1.0, 26), (412, 0.55, 14), (1130, 0.22, 7)], 0.9, 0.35)
latch = hit(0.09, [(236, 0.7, 18), (1720, 0.42, 9), (2950, 0.2, 5)], 0.8, 0.6)
spring = hit(0.10, [(294, 0.8, 16), (2140, 0.4, 8), (3480, 0.2, 5)], 0.7, 0.65)
settle = hit(0.08, [(196, 0.6, 20), (640, 0.25, 9)], 0.35, 0.3)

save("deck_start.wav", place(0.20, (0, 1.0, press), (0.034, 0.8, latch)), 0.6)
save("deck_stop.wav", place(0.20, (0, 0.9, spring), (0.026, 0.6, settle)), 0.5)
