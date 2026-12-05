#!/usr/bin/env python3
"""Writes static/sounds/chime.wav: the soft two-note chime the break screen plays.

Synthesized here (sine tones with a gentle attack and decay) so the sound has no
third-party license. Python standard library only. Run from the repo root:

    python3 scripts/make-chime.py
"""

import math
import struct
import wave
from pathlib import Path

RATE = 22050  # Hz, mono, 16-bit
VOLUME = 0.35  # of full scale; meant to be noticeable, not startling
# (start seconds, frequency Hz, length seconds): E5 then A5.
NOTES = [(0.0, 659.25, 0.9), (0.18, 880.0, 1.1)]
LENGTH = 1.3  # seconds


def sample(t: float) -> float:
    total = 0.0
    for start, freq, length in NOTES:
        dt = t - start
        if 0.0 <= dt < length:
            attack = min(1.0, dt / 0.01)  # 10 ms fade-in avoids a click
            decay = math.exp(-4.0 * dt / length)
            fade = min(1.0, (length - dt) / 0.05)  # fade out before cutting off
            tone = math.sin(2 * math.pi * freq * dt) + 0.2 * math.sin(4 * math.pi * freq * dt)
            total += attack * decay * fade * tone
    return total


def main() -> None:
    frames = [sample(i / RATE) for i in range(int(LENGTH * RATE))]
    peak = max(abs(f) for f in frames) or 1.0
    data = b"".join(struct.pack("<h", round(f / peak * VOLUME * 32767)) for f in frames)
    out = Path(__file__).resolve().parent.parent / "static" / "sounds" / "chime.wav"
    with wave.open(str(out), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(data)
    print(f"wrote {out}")


if __name__ == "__main__":
    main()
