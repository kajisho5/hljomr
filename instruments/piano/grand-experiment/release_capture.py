"""Capture with a licensed local VST3, without touching standalone settings."""

import hashlib
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from release_cases import challenge, durations, label, trials

sys.path.insert(0, str(Path(__file__).resolve().parent / "motion_study" / "ref"))
from host import block, fs, mido, play, taps, w


def take(c):
    k, g, a, b, p = c[:5]
    n = c[-1]
    vel = c[5] if len(c) == 7 else 76
    tag = label(*c)
    events = [(0, (176, 64, p))]
    for i, h in enumerate(durations(a, b)[:n]):
        events += taps((150 + i * g) / 1000, k, vel, h / 1000, 64)
    events.append((3.22, (176, 64, 0)))
    path = w / (tag + ".f32")
    assert not path.exists() and not (w / (tag + ".mid")).exists()
    x, lat, signature = play("Pt", events, 4.0, tag)
    assert fs == 48000 and block == 64 and lat == 0 and x.shape == (192000, 2)
    assert np.isfinite(x).all() and 0 < np.max(abs(x)) < 1
    midi = mido.MidiFile(w / (tag + ".mid"))
    assert midi.ticks_per_beat == 24000
    pos = 0
    actual = []
    for m in midi.tracks[0]:
        pos += m.time
        if not m.is_meta:
            actual.append((pos, tuple(m.bytes())))
    assert actual == [(round(t * fs), e) for t, e in events]
    with path.open("xb") as f:
        x.tofile(f)
    return tag, signature, hashlib.sha256(path.read_bytes()).hexdigest()


def run(expected=None, extra=False):
    assert not any(w.iterdir()), "use fresh GRAND_DATA"
    with ProcessPoolExecutor(3) as pool, (w / "private.csv").open("x") as f:
        jobs = [(*c, n) for c in challenge() for n in (2, 9)] if extra else trials()
        for tag, signature, checksum in pool.map(take, jobs):
            if expected is None:
                expected = signature
            assert expected == signature
            print(tag, signature, checksum, sep=",", file=f, flush=True)
            print(tag, flush=True)


if __name__ == "__main__":
    run(extra="--challenge" in sys.argv)
