"""Play the 24 pieces and measure every key of the plucked and bowed instruments.

usage: measure.py OUT   (run from the repository root after building the three programs)
"""
import csv
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

RATE = 48000
ROOT = Path(__file__).resolve().parents[3]
PIECES = Path(__file__).resolve().parent / "pieces"
PLUCK = ROOT / "shared/keisan-pluck/target/release/keisan-pluck"
BOW = ROOT / "shared/keisan-bow/target/release/keisan-bow"
PIANO = ROOT / "instruments/piano/keisan-grand-strike/engine/target/release/render"
KEYS = {
    "classical-guitar": (40, 83), "acoustic-guitar": (40, 84), "ukulele": (60, 84), "mandolin": (55, 93),
    "bouzouki": (48, 88), "lute": (43, 81), "oud": (36, 79), "banjo": (50, 89), "shamisen": (47, 84),
    "biwa": (40, 79), "sitar": (43, 81), "harp": (24, 103), "harpsichord": (29, 89), "zither": (36, 91),
    "violin": (55, 100), "viola": (48, 91), "cello": (36, 81), "double-bass": (28, 67),
    "viola-da-gamba": (38, 86), "erhu": (62, 93),
}
BOWED = set(list(KEYS)[14:])
PIANO_PIECES = ("bach", "satie", "chords", "scale")


def hz(key):
    return 440 * 2 ** ((key - 69) / 12)


def cents(sound, key, bowed):
    """Pitch of the strongest of the first four partials, in cents from equal temperament."""
    part = sound[12000:12000 + (30000 if bowed else 16000)]
    size = 1 << 19
    power = np.abs(np.fft.rfft(part * np.hanning(len(part)), size))
    found = []
    for n in range(1, 5):
        a, b = (int(hz(key) * n * x * size / RATE) for x in (0.965, 1.035))
        i = a + power[a:b + 1].argmax()
        found.append((power[i], 1200 * np.log2(i * RATE / size / n / hz(key))))
    return max(found)[1]


def repeats(sound, key):
    """Correlation of a bowed note with itself four periods later. A rough note does not repeat."""
    part, step = sound[24000:44000], int(round(RATE / hz(key) * 4))
    return max(np.corrcoef(part[:-step - j], part[step + j:])[0, 1] for j in range(-3, 4))


def scan(job):
    name, force, out = job
    bowed = name in BOWED
    low, high = KEYS[name]
    file = out / f"{name}-{force}.f32"
    subprocess.run([BOW if bowed else PLUCK, name, "scan", file, str(low), str(high), str(force)], check=True)
    sounds = np.fromfile(file, "<f4").reshape(-1, RATE)
    file.unlink()
    keys = np.arange(len(sounds)) + low
    part = sounds[:, 20000:44000] if bowed else sounds[:, 2400:20000]
    level = 20 * np.log10(np.sqrt((part ** 2).mean(1)) + 1e-12)
    off = level - np.polynomial.Polynomial.fit(keys, level, 3)(keys)
    pitch = np.array([cents(x, k, bowed) for x, k in zip(sounds, keys)])
    rough = sum(repeats(x, k) < 0.9 for x, k in zip(sounds, keys)) if bowed else ""
    return [name, force, len(keys), f"{off.std():.1f}", sum(abs(off) > 6), rough,
            f"{np.median(pitch):.0f}", f"{pitch[abs(pitch).argmax()]:.0f}", sum(abs(pitch) > 10)]


def play(job):
    name, out = job
    program = [PIANO] if name in PIANO_PIECES else [BOW if name in BOWED else PLUCK, name]
    subprocess.run([*program, PIECES / f"{name}.txt", out / f"{name}.wav"], check=True, stdout=subprocess.DEVNULL)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    with ThreadPoolExecutor(4) as pool:
        list(pool.map(play, [(name, out) for name in [*KEYS, *PIANO_PIECES]]))
        rows = list(pool.map(scan, [(name, force, out) for name in KEYS for force in (0.35, 0.9)]))
    with (out / "keys.csv").open("w", newline="") as f:
        table = csv.writer(f, lineterminator="\n")
        table.writerow(["instrument", "force", "keys", "level_spread_db", "keys_over_6_db", "rough_keys",
                        "median_cents", "largest_cents", "keys_over_10_cents"])
        table.writerows(rows)
