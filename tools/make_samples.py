"""Makes the recordings of examples/sampler, all computed: nothing in them is
anybody else's. Run from the repository: python tools/make_samples.py"""

import math
import random
import struct
from pathlib import Path

RATE = 16_000
FOLDER = Path(__file__).parent.parent / "examples" / "sampler" / "samples"


def save(name, samples, key, repeat=None):
    """A 16-bit WAV file; its `smpl` chunk says the MIDI key and what repeats."""
    peak = max(abs(s) for s in samples)
    values = [round(s / peak * 31_000) for s in samples]
    data = struct.pack(f"<{len(values)}h", *values)
    form = struct.pack("<HHIIHH", 1, 1, RATE, RATE * 2, 2, 16)
    loops = [] if repeat is None else [(0, 0, repeat, len(values) - 1, 0, 0)]
    sampler = struct.pack("<9I", 0, 0, 10**9 // RATE, key, 0, 0, 0, len(loops), 0)
    sampler += b"".join(struct.pack("<6I", *loop) for loop in loops)
    chunks = b""
    for kind, body in ((b"fmt ", form), (b"smpl", sampler), (b"data", data)):
        chunks += kind + struct.pack("<I", len(body)) + body
    head = b"RIFF" + struct.pack("<I", 4 + len(chunks)) + b"WAVE"
    (FOLDER / name).write_bytes(head + chunks)


def kick():
    """A sine that falls from 160 to 45 Hz."""
    phase, out = 0.0, []
    for i in range(int(RATE * 0.28)):
        t = i / RATE
        phase += (45 + 115 * math.exp(-t * 30)) / RATE
        out.append(math.sin(phase * math.tau) * math.exp(-t * 14) * (1 - t / 0.28))
    save("kick.wav", out, 36)


def snare(noise):
    """A drum skin and the rattle of its wires."""
    out = []
    for i in range(int(RATE * 0.25)):
        t = i / RATE
        skin = math.sin(t * 190 * math.tau) * math.exp(-t * 28)
        wires = noise.uniform(-1, 1) * math.exp(-t * 18)
        out.append((skin + wires * 0.8) * (1 - t / 0.25))
    save("snare.wav", out, 38)


def string(noise):
    """A plucked string (Karplus and Strong): noise that goes round a delay."""
    period = RATE / 220.0
    line = [noise.uniform(-1, 1) for _ in range(int(period) + 2)]
    out = []
    for i in range(int(RATE * 1.2)):
        if i < len(line):
            out.append(line[i])
            continue
        # The average of two delays half a sample from each other's middle.
        at = i - period + 0.5
        whole = math.floor(at)
        part = at - whole
        delayed = out[whole] * (1 - part) + out[whole + 1] * part if whole + 1 < i else 0
        before = out[whole - 1] * (1 - part) + out[whole] * part if whole > 0 else delayed
        out.append((delayed + before) / 2 * 0.996)
    length = len(out)
    save("string.wav", [s * min(1, (length - i) / 1600) for i, s in enumerate(out)], 57)


def choir():
    """Three singers on an "ah": harmonics shaped by the formants of a mouth. What
    repeats is a second long, in which each singer has whole periods."""
    attack, turn = RATE // 5, RATE
    formants = ((750, 90, 1.0), (1150, 110, 0.6), (2600, 160, 0.25))
    out = [0.0] * (attack + turn)
    for hertz, start in ((220, 0.0), (219, 0.3), (222, 0.7)):
        for harmonic in range(1, int(7000 / hertz)):
            f = hertz * harmonic
            level = sum(a / (1 + ((f - c) / w) ** 2) for c, w, a in formants)
            level = (level + 0.03) / harmonic**0.5
            step = f * math.tau / RATE
            phase = start * math.tau * harmonic * harmonic
            for i in range(len(out)):
                out[i] += level * math.sin(step * i + phase)
    save("choir.wav", [s * min(1, i / attack) for i, s in enumerate(out)], 57, attack)


if __name__ == "__main__":
    FOLDER.mkdir(parents=True, exist_ok=True)
    noise = random.Random(4)
    kick()
    snare(noise)
    string(noise)
    choir()
