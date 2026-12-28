"""EXP-PNO-17. Compare the receiving key with the struck C4 unchanged."""
import argparse
import json
from pathlib import Path

import numpy as np

from check_coupled import RATE, band, read
from check_partials import CONFIGS, isolate

ROOT = Path("results/receiver")
START = RATE // 2
STOP = START + 5 * RATE


def rms(x):
    return round(float(10 * np.log10(np.mean(x ** 2))), 2)


def decay(x, start=START, stop=STOP):
    # Remaining energy within the selected observation window only. These are relative
    # crossings in a finite recording, not extrapolated reverberation times.
    power = x[start:stop] ** 2
    energy = np.cumsum(power[::-1])[::-1]
    assert energy[0] > 0
    times = []
    for fraction in (.1, .01):
        crossing = np.flatnonzero(energy <= fraction * energy[0])[0]
        times.append(round(float(crossing / RATE), 3))
    return times


def dips(x, key, harmonic):
    times, levels = band(x, key, harmonic)
    turns = np.diff(levels)
    troughs = np.flatnonzero((turns[:-1] < 0) & (turns[1:] >= 0)) + 1
    peaks = np.flatnonzero((turns[:-1] > 0) & (turns[1:] <= 0)) + 1
    pairs = []
    for i in troughs:
        following = peaks[peaks > i]
        if times[i] < .4 or not following.size:
            continue
        j = following[0]
        if times[j] <= 5.5 and levels[j] - levels[i] >= 1:
            pairs.append(dict(dip=float(times[i]), peak=float(times[j]),
                              rise=round(float(levels[j] - levels[i]), 2)))
    return pairs


def analyse():
    results, sounds = {}, {}
    for key, coupling in ((72, 0), (72, 100), (73, 100)):
        for first, second in CONFIGS:
            prefix = f"receiver/{key}-{first}-{second}-{coupling}-"
            opened = read(prefix + "open", 6 * RATE)
            change = opened - read(prefix + "damped", 6 * RATE)
            if not coupling:
                assert not change.any(), prefix
                continue
            windows = change[START:STOP].reshape(5, RATE)
            name = f"{key}-{first}-{second}"
            levels = [rms(x) for x in windows]
            results[name] = dict(rms=levels, overall=rms(windows), remaining=decay(change),
                                 fundamental=dips(change, key, 1), second=dips(change, key, 2))
            # Hold the end fixed while moving the start across the first beat.
            results[name]["one_percent_by_start_ms"] = {
                str(ms): decay(change, ms * RATE // 1000)[1] for ms in (400, 500, 600, 700)
            }
            sounds[name] = (opened, change)
            print(name, levels, results[name]["overall"], results[name]["remaining"])

    # Compare like-for-like settings, not just the two endpoints.
    for key in (72, 73):
        for second in (0, 2):
            aligned, split = [results[f"{key}-{a}-{second}"] for a in (0, 2)]
            assert split["rms"][0] < aligned["rms"][0]
            assert split["rms"][1] > aligned["rms"][1]
            assert split["remaining"][1] > aligned["remaining"][1]
            if key == 72:
                for ms, value in split["one_percent_by_start_ms"].items():
                    assert value > aligned["one_percent_by_start_ms"][ms]
    for a in (0, 2):
        ref = results[f"72-{a}-0"]
        other = results[f"72-{a}-2"]
        assert abs(ref["rms"][1] - other["rms"][1]) < .1
        assert not ref["second"] and other["second"]
        for b in (0, 2):
            row = results[f"72-{a}-{b}"]
            assert bool(row["fundamental"]) == bool(a)
            assert row["rms"][0] > results[f"73-{a}-{b}"]["rms"][0] + 20
    return results, sounds


def pack(results, sounds):
    from pack_unison import compress_pcm
    from scipy.signal import resample_poly

    dest = Path("results/listening/receiver")
    dest.mkdir(parents=True, exist_ok=True)
    groups = {}

    def add(name, signal, gain, metric):
        y = resample_poly(signal, 1, 2) * gain
        ramp = np.linspace(0., 1., 240)
        y[:240] *= ramp
        y[-240:] *= ramp[::-1]
        assert 0 < abs(y).max() < .98, name
        groups.setdefault(name, []).append((np.rint(y * 32767).astype("<i2"), metric))

    for a, b in CONFIGS:
        name = f"72-{a}-{b}"
        opened, x = sounds[name]
        row = results[name]
        add("resonance", x, 64, row["remaining"][1])
        for i, gain in enumerate((128, 512, 2048)):
            start = START + i * RATE
            add(f"window{i}", x[start:start + RATE], gain, row["rms"][i])
        if b == 0:
            add("lower", isolate(x, 2), 64, row["fundamental"])
        if a == 0:
            add("upper", isolate(x, 4), 1024, row["second"])
        if a == b:
            add("strike", opened, 6, None)
    for key in (72, 73):
        name = f"{key}-2-2"
        add("adjacent", sounds[name][1], 64, results[name]["rms"][0])
    index = {}
    for name, items in groups.items():
        pcm, values = zip(*items)
        (dest / f"{name}.bin").write_bytes(compress_pcm(np.concatenate(pcm)))
        index[name] = dict(length=pcm[0].size, values=values)
    (dest / "index.js").write_text("const RECEIVER = " + json.dumps(index, allow_nan=False) + ";\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--pack", action="store_true")
    args = parser.parse_args()
    report, audio = analyse()
    (ROOT / "summary.json").write_text(json.dumps(report, indent=2, allow_nan=False) + "\n")
    if args.pack:
        pack(report, audio)
