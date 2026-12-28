"""EXP-PNO-16. Vary only the two C4 spreads and the receiving C5."""
import argparse
import json
from pathlib import Path

import numpy as np

from check_coupled import RATE, read
from check_sweep import first_dip, resonance

CONFIGS = ((0, 0), (2, 0), (0, 2), (2, 2))
ROOT = Path("results/partials")


def isolate(x, harmonic):
    # Offline listening aid, not a string stem. Zero padding prevents
    # circular wraparound. Preserve phase and taper the band edges.
    center = 440 * 2 ** (-9 / 12) * harmonic
    n = len(x) + RATE
    distance = abs(np.fft.rfftfreq(n, 1 / RATE) - center)
    mask = .5 + .5 * np.cos(np.pi * np.clip((distance - 15) / 15, 0, 1))
    return np.fft.irfft(np.fft.rfft(x, n) * mask, n)[:len(x)]


def analyse():
    rows = []
    groups = {}

    def add(name, samples, value):
        groups.setdefault(name, []).append((samples, value))

    for a, b in CONFIGS:
        base = f"partials/{a}-{b}-"
        held = read(base + "2-100-held", 216000)
        row = dict(first=a, second=b)
        add("held", held, None)
        for i in (1, 2):
            # All four second partials have an attack transient at 150 ms.
            # Use the same post-attack interval for both bands and all rows.
            dip, rise = first_dip(held, 60, i, start=.30)
            row[f"dip{i}"], row[f"rise{i}"] = dip, rise
            clip = isolate(held, i)
            row[f"late{i}"] = round(float(10 * np.log10(
                np.mean(clip[3 * RATE // 2:5 * RATE // 2] ** 2))), 2)
            add(f"band{i}", clip, dip)
            if (a, b) == (2, 2):
                add("pair", clip, dip)
        for receiver, scale in ((2, 100), (0, 100), (2, 0)):
            prefix = base + f"{receiver}-{scale}-"
            opened = read(prefix + "octave", 144000)
            closed = read(prefix + "damped", 144000)
            diff = opened - closed
            early, late, hz = resonance(diff, scale)
            if scale:
                row[f"c5_{receiver}"] = dict(early=early, late=late, hz=hz)
                add(f"tail{receiver}", diff, late)
                if (a, b) == (2, 2):
                    add("receiver", diff, late)
        rows.append(row)
    for tag, old in (("held", "beat-60"), ("octave", "octave"), ("damped", "damped")):
        control = Path("results") / f"{old}.f32"
        assert (ROOT / f"2-2-2-100-{tag}.f32").read_bytes() == control.read_bytes(), tag
    # Verify that the changes follow the selected band, and that the
    # receiving key has a measurable effect with the strike held fixed.
    for row in rows:
        if row["first"]:
            assert 1.4 < row["dip1"] < 1.8, row
        else:
            assert row["dip1"] is None, row
        assert row["dip2"] is not None, row
        assert row["c5_2"]["early"] < row["c5_0"]["early"], row
        assert row["c5_2"]["late"] > row["c5_0"]["late"], row
    for aligned, split in zip(rows[:2], rows[2:]):
        assert split["dip2"] < aligned["dip2"], (aligned, split)
        assert split["late2"] > aligned["late2"], (aligned, split)
        assert abs(split["late1"] - aligned["late1"]) < .1
    for aligned, split in zip(rows[::2], rows[1::2]):
        assert abs(split["late2"] - aligned["late2"]) < .1
    groups["receiver"].reverse()  # 0 cents then 2 cents, C4 held constant
    return rows, groups


def pack(groups):
    from pack_unison import compress_pcm
    from scipy.signal import resample_poly

    dest = Path("results/listening/partials")
    dest.mkdir(parents=True, exist_ok=True)
    metrics = {}
    for name, group in groups.items():
        gain = {"tail0": 64, "tail2": 64, "receiver": 64, "band2": 48}.get(name, 6)
        pcm = []
        for x, value in group:
            y = resample_poly(x, 1, 2) * gain
            y[:120] *= np.linspace(0., 1., 120)
            y[-1200:] *= np.linspace(1., 0., 1200)
            assert 0 < abs(y).max() < .98, name
            pcm.append(np.rint(y * 32767).astype("<i2"))
        (dest / f"{name}.bin").write_bytes(compress_pcm(np.concatenate(pcm)))
        metrics[name] = [v for _, v in group]
    (dest / "index.js").write_text("const PARTIALS = " + json.dumps(metrics, allow_nan=False) + ";\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--pack", action="store_true")
    args = parser.parse_args()
    records, clips = analyse()
    for record in records:
        print(record)
    (ROOT / "summary.json").write_text(json.dumps(records, allow_nan=False, indent=2) + "\n")
    if args.pack:
        pack(clips)
