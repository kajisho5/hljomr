"""EXP-PNO-19. Measure one late, shallow return in a sustained note."""
import argparse
import json
import math
from pathlib import Path

import numpy as np

from check_coupled import RATE, read

ROOT = Path("results/tuning")
KEYS = (60, 69, 72, 84)
VELOCITIES = (40, 87, 120)
WINDOW = np.hanning(8640)
TIMES = np.arange(9, 792) / 100


def frequency(key):
    return 440 * 2 ** ((key - 69) / 12)


def spread(key, tick):
    f = frequency(key)
    cents = min(tick / 100, 1200 / (math.log(2) * f))
    ratio = 2 ** (cents / 2400)
    return round(cents, 5), round(f * (ratio - 1 / ratio), 6)


def levels(x, key, harmonic):
    frames = np.lib.stride_tricks.sliding_window_view(x, len(WINDOW))[::480]
    # Use the same Hann demodulation as EXP18 without materializing a
    # complex copy of the overlapping frames for each candidate.
    if harmonic:
        phase = 2 * np.pi * harmonic * frequency(key) / RATE * np.arange(len(WINDOW))
        re = np.einsum("ij,j->i", frames, WINDOW * np.cos(phase))
        im = np.einsum("ij,j->i", frames, WINDOW * np.sin(phase))
        amplitude = 2 * np.hypot(re, im) / WINDOW.sum()
    else:
        power = np.lib.stride_tricks.sliding_window_view(x * x, len(WINDOW))[::480]
        amplitude = np.sqrt(np.einsum("ij,j->i", power, WINDOW) / WINDOW.sum())
    assert len(amplitude) == len(TIMES) and np.all(amplitude > 0)
    return 20 * np.log10(amplitude / amplitude[TIMES <= .30].max())


def turns(level):
    delta = np.diff(level)
    low = np.flatnonzero((delta[:-1] < 0) & (delta[1:] >= 0)) + 1
    high = np.flatnonzero((delta[:-1] > 0) & (delta[1:] <= 0)) + 1
    events = []
    for i in low:
        later = high[high > i]
        if TIMES[i] < .30 or not later.size:
            continue
        j = later[0]
        gain = level[j] - level[i]
        if gain >= 1:
            events.append(dict(dip=float(TIMES[i]), peak=float(TIMES[j]),
                               gain=float(gain), db=float(level[j])))
    return events


def describe(level):
    events = turns(level)
    counts = [sum(e["db"] >= -db for e in events) for db in (35, 40, 45)]
    valid = [e for e in events if e["db"] >= -40]
    ok = len(valid) == 1 and valid[0]["gain"] <= 3 and valid[0]["db"] <= -25
    return dict(events=events, counts=counts, last40=float(TIMES[level >= -40][-1]), meets=ok)


def measure(key, v, tick):
    x = read(f"tuning/{key}-{v}-{tick}", 8 * RATE)
    effective, hz = spread(key, tick)
    return dict(key=key, velocity=v, ticks=tick, effective=effective, hz=hz,
                fundamental=describe(levels(x, key, 1)), second=describe(levels(x, key, 2)),
                full=describe(levels(x, key, 0)))


# Ticks are hundredths of a cent.
# Refine around the transitions seen on the initial velocity-87 sweep.
GRID = {
    60: (0, 150, 170, 175, 185, 200, 300),
    69: (0, 60, 65, 75, 85, 100, 150, 178, 200),
    72: (0, 140, 150, 153, 154, 155, 165, 175, 200),
    84: (0, 50, 55, 60, 65, 70, 75, 150, 200),
}


def cases():
    for key in KEYS:
        for v in VELOCITIES:
            scan = set(GRID[key])
            if v == 87:
                scan.update((50, 75, 100, 125, 150))
                if key != 84:
                    scan.update((175, 250, 300))
            for n in sorted(scan):
                yield key, v, n

# The same nominal frequency difference as 1.50 cents on C5, rounded to 0.01 cent.
SAME_HZ = {60: 300, 69: 178, 72: 150, 84: 75}


def rank(row):
    # Give priority to notes that pass both tests, then to the full sound.
    # If neither passes, prefer a single weak return over a deep modulation.
    def distance(band):
        heard = [e for e in band["events"] if e["db"] >= -40]
        if len(heard) != 1:
            return (2, abs(len(heard) - 1), 0)
        e = heard[0]
        offset = abs(e["gain"] - 2) + abs(e["db"] + 32.5) / 7.5
        return (int(e["gain"] > 3), max(0., e["db"] + 25), offset)
    full, base = row["full"], row["fundamental"]
    primary = base if base["meets"] and not full["meets"] else full
    return (not full["meets"], not base["meets"], distance(primary),
            distance(base), row["ticks"])


def verify(report):
    for key in KEYS:
        for v in VELOCITIES:
            entry = report[f"{key}-{v}"]
            grid = entry["candidates"]
            assert entry["selected"] in GRID[key]
            assert grid[0]["fundamental"]["counts"] == [0, 0, 0]
            assert abs(grid[SAME_HZ[key]]["hz"] - spread(72, 150)[1]) < .002
            for row in grid.values():
                assert row["hz"] <= 1.000001
                for field in ("fundamental", "full", "second"):
                    metric = row[field]
                    assert metric["counts"] == sorted(metric["counts"])
                    assert metric["last40"] < TIMES[-1]
    ref = report["72-87"]["candidates"]
    assert ref[150]["fundamental"]["counts"] == [1, 1, 2]
    assert ref[200]["fundamental"]["counts"] == [2, 2, 2]


def analyse():
    data = {}
    for key, velocity, tick in cases():
        row = measure(key, velocity, tick)
        data.setdefault((key, velocity), {})[tick] = row
    report = {}
    for (key, v), grid in data.items():
        # Only the shared per-key grid participates in velocity comparisons.
        best = min((grid[n] for n in GRID[key]), key=rank)
        def fmt(r):
            return (r["counts"], [(e["dip"], round(e["gain"], 2), round(e["db"], 2))
                                  for e in r["events"] if e["db"] >= -40], r["meets"])
        print(key, v, best["ticks"], fmt(best["fundamental"]), fmt(best["full"]))
        report[f"{key}-{v}"] = dict(selected=best["ticks"], candidates=grid)
    return report


def render():
    import subprocess
    args = ["cargo", "run", "--release", "--locked", "--offline", "--manifest-path",
            "physics/Cargo.toml", "--example", "register_tuning", "--"]
    subprocess.run(args + ["%d-%d-%d" % case for case in cases()], check=True)


def pack(report):
    from pack_unison import compress_pcm
    from scipy.signal import resample_poly

    dest = Path("results/listening/tuning")
    dest.mkdir(parents=True, exist_ok=True)
    index = {}
    for name, entry in report.items():
        key, v = map(int, name.split("-"))
        picked = entry["selected"]
        pcm, metadata = [], []
        for tick in dict.fromkeys([0, 200, picked, 150, SAME_HZ[key]]):
            row = entry["candidates"][tick]
            x = read(f"tuning/{name}-{tick}", 8 * RATE)
            # All clips have the same gain, including the three velocities.
            y = resample_poly(x[:6 * RATE], 1, 2) * 5
            y[-1200:] *= np.linspace(1., 0., 1200)
            assert 0 < abs(y).max() < .98, (name, tick)
            # The site reuses this PCM for the 0.5–5 s excerpt at triple gain.
            assert 3 * abs(y[12000:120000]).max() < .98, (name, tick)
            pcm.append(np.rint(y * 32767).astype("<i2"))
            meta = dict(tick=tick, effective=row["effective"], hz=row["hz"])
            for field in ("fundamental", "full"):
                group = row[field]
                dips = [e for e in group["events"] if e["db"] >= -40]
                assert all(e["peak"] < 5.90 for e in dips)
                meta[field] = dict(dips=[e["dip"] for e in dips], meets=group["meets"])
                if len(dips) == 1:
                    meta[field].update({k: round(dips[0][k], 2) for k in ("gain", "peak", "db")})
            metadata.append(meta)
        (dest / f"{name}.bin").write_bytes(compress_pcm(np.concatenate(pcm)))
        index[name] = dict(length=len(pcm[0]), selected=picked, sameHz=SAME_HZ[key], values=metadata)
    (dest / "index.js").write_text("const TUNING = " + json.dumps(index, allow_nan=False) + ";\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--render", action="store_true", help="generate the full set first")
    parser.add_argument("--pack", action="store_true")
    args = parser.parse_args()
    if args.render:
        render()
    report = analyse()
    verify(report)
    (ROOT / "summary.json").write_text(json.dumps(report, indent=2, allow_nan=False) + "\n")
    if args.pack:
        pack(report)
