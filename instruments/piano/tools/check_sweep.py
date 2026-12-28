"""EXP-PNO-15. Analyse a dry 4 x 3 sweep, optionally pack listening groups."""

import argparse
import json
from pathlib import Path

import numpy as np

from check_coupled import RATE, band, read

KEYS = (60, 69)
SPREADS = (0, 1, 2, 3)
CONTACTS = (0, 50, 100)
ROOT = Path("results/coupling")


def first_dip(x, key, harmonic=1, start=0.):
    # 180 ms Hann window, centres 10 ms apart. Require a 1 dB recovery
    # before the recording ends. Do not report an endpoint as a beat.
    times, levels = band(x, key, harmonic)
    minima = np.flatnonzero((np.diff(levels)[:-1] < 0) & (np.diff(levels)[1:] >= 0)) + 1
    for i in minima:
        if times[i] < start:
            continue
        rise = levels[i:].max() - levels[i]
        if rise >= 1:
            return round(float(times[i]), 2), round(float(rise), 2)
    return None, None


def free_dip(key, cents):
    # No coupling: geometric centre f, two strings at f/r and f*r.
    f = 440 * 2 ** ((key - 69) / 12)
    r = 2 ** (cents / 2400)
    return .012 + .5 / (f * (r - 1 / r))


def resonance(change, contact):
    if contact == 0:
        assert not np.any(change), "unstruck note leaked across a disconnected bridge"
        return None, None, None
    early = change[RATE // 2:3 * RATE // 2]
    late = change[3 * RATE // 2:5 * RATE // 2]
    peak = int(np.argmax(abs(np.fft.rfft(early * np.hanning(RATE)))))
    assert 520 <= peak <= 528, peak

    def rms(x):
        power = np.mean(x ** 2)
        assert power > 0
        return round(float(10 * np.log10(power)), 2)

    return rms(early), rms(late), peak


def analyse():
    data = []
    for cents in SPREADS:
        for contact in CONTACTS:
            prefix = f"coupling/{cents}-{contact}-"
            row = dict(cents=cents, contact=contact)
            for key in KEYS:
                x = read(prefix + f"beat-{key}", 216000)
                dip, rise = first_dip(x, key)
                if not cents:
                    assert dip is None, (key, contact, dip)
                elif not contact:
                    assert dip is not None and abs(dip - free_dip(key, cents)) < .02
                row[f"dip{key}"], row[f"rise{key}"] = dip, rise
            change = read(prefix + "octave", 144000) - read(prefix + "damped", 144000)
            row["early"], row["late"], row["peak"] = resonance(change, contact)
            data.append(row)
    # A swapped or ignored setting can pass the zero-contact controls.
    # Check ordering in this model without imposing it on C4 vs coupling.
    by_setting = {(r["cents"], r["contact"]): r for r in data}
    for contact in CONTACTS:
        for key in KEYS:
            dips = [by_setting[c, contact][f"dip{key}"] for c in SPREADS[1:]]
            assert None not in dips and dips[0] > dips[1] > dips[2], (key, contact, dips)
    a4 = [by_setting[2, contact]["dip69"] for contact in CONTACTS]
    assert a4[0] > a4[1] > a4[2], a4
    aligned, spread = by_setting[0, 100], by_setting[2, 100]
    assert spread["early"] < aligned["early"] and spread["late"] > aligned["late"]
    # The EXP14 control has an independently checked, unchanged rendering.
    for name in ("beat-60", "beat-69", "damped", "octave"):
        assert (ROOT / f"2-100-{name}.f32").read_bytes() == Path(f"results/{name}.f32").read_bytes(), name
    return data


def pack(data):
    from scipy.signal import resample_poly
    from pack_unison import compress_pcm

    dest = Path("results/listening/sweep")
    dest.mkdir(parents=True, exist_ok=True)
    groups = {}

    def add(name, x, gain, metric):
        y = resample_poly(x, 1, 2) * gain
        y[-1200:] *= np.linspace(1., 0., 1200)
        assert np.max(abs(y)) < .98
        groups.setdefault(name, []).append((np.rint(y * 32767).astype("<i2"), metric))

    for row in data:
        cents, contact = row["cents"], row["contact"]
        prefix = f"coupling/{cents}-{contact}-"
        for key in KEYS:
            x = read(prefix + f"beat-{key}", 216000)
            add(f"beat-{key}-{contact}", x, 6, row[f"dip{key}"])
        # Subtract in float before either resampling or quantising.
        opened = read(prefix + "octave", 144000)
        add(f"opened-{cents}", opened, 6, None)
        change = opened - read(prefix + "damped", 144000)
        add(f"transfer-{cents}", change, 64, row["early"])

    metrics = {}
    for name, group in groups.items():
        pcm, values = zip(*group)
        (dest / f"{name}.bin").write_bytes(compress_pcm(np.concatenate(pcm)))
        metrics[name] = values
    (dest / "index.js").write_text("const SWEEP = " + json.dumps(metrics, allow_nan=False) + ";\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--pack", action="store_true")
    args = parser.parse_args()
    records = analyse()
    report = json.dumps(records, allow_nan=False, indent=2)
    (ROOT / "summary.json").write_text(report + "\n")
    print("cents contact% C4(s) rise(dB) A4(s) rise(dB) early(dBFS) late(dBFS) peak(Hz)")
    for record in records:
        print(*record.values())
    if args.pack:
        pack(records)
