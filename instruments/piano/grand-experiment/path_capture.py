"""Synthetic isolated notes on the local VST3. Keep the output private."""

import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent / "motion_study" / "ref"))
from host import block, fs, mido, play, taps, w


def take(pair):
    k, v = pair
    tag = f"K{k}-V{v}"
    data = w / (tag + ".f32")
    assert not data.exists() and not (w / (tag + ".mid")).exists()
    ev = taps(0.150, k, v, 1.65, 64)
    a, lat, cfg = play("Pt", ev, 2.0, tag)
    assert fs == 48000 and block == 64 and lat == 0 and a.shape == (96000, 2)
    assert np.isfinite(a).all() and 0 < np.max(abs(a)) < 1
    mid = mido.MidiFile(w / (tag + ".mid"))
    assert mid.ticks_per_beat == 24000 and [
        (m.time, tuple(m.bytes())) for m in mid.tracks[0] if not m.is_meta
    ] == [(7200, (144, k, v)), (79200, (128, k, 64))]
    with data.open("xb") as f:
        a.tofile(f)
    return tag, cfg


def run(expected=None, extra=False):
    assert not any(w.iterdir())
    with ProcessPoolExecutor(3) as pool:
        for tag, s in pool.map(
            take,
            [
                (k, v)
                for v in [76, 115, 38]
                for k in (
                    (48, 49, 50, 51, 52, 53, 54, 56, 58, 59, 61, 63, 73, 75)
                    if extra
                    else (55, 60, 64, 67, 68, 69, 70, 72, 57, 62, 65, 66, 71, 74, 76)
                )
            ],
        ):
            if expected is None:
                expected = s
            assert s == expected
            print(tag, flush=True)


if __name__ == "__main__":
    run(extra="--extra" in sys.argv)
