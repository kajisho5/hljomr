"""EXP-PNO-18. Observe C5 through two minima and test direct-strike unison."""
import argparse
import json
from pathlib import Path

import numpy as np

from check_coupled import RATE, band, read
from check_partials import CONFIGS, isolate

ROOT = Path("results/motion")
EVENTS = ((.8, 1.21), (2.33, 2.79))
TICKS = (0, 2, 3, 4, 5, 6, 7, 8)


def load(a, b, scale, state, verify):
    raw = np.fromfile(ROOT / f"{a}-{b}-{scale}-{state}.f32", "<f4")
    data = raw.reshape(168000, 13).astype(float)
    assert np.isfinite(data).all() and not np.any(data[:576])
    if verify:
        ref = read(f"receiver/72-{a}-{b}-{scale}-{state}", 288000)
        np.testing.assert_array_equal(data[:, 0], ref[:len(data)])
    return data


def snapshot(signals, modes, time):
    # Centre a 60 ms window on the EXP17 times. Use matched windows
    # for both strings; instantaneous zero crossings are not beat minima.
    i = round(time * RATE)
    sl = slice(i - 1440, i + 1440)
    y = signals[:, sl]
    left, right, mean, diff, contact, output = y
    squares = np.mean(y * y, axis=1)
    total = (squares[0] + squares[1]) / 2
    np.testing.assert_allclose(total, squares[2] + squares[3], rtol=1e-12)
    corr = np.mean(left * right) / np.sqrt(squares[0] * squares[1])
    phase = np.hanning(len(mean)) * np.exp(-2j * np.pi * 523.25113 * np.arange(len(mean)) / RATE)
    angle = abs(np.angle((left @ phase) * np.conj(right @ phase), deg=True))
    return dict(time=time, phase_deg=round(float(angle), 2), correlation=round(float(corr), 5),
                common_pct=round(float(100 * squares[2] / total), 2),
                pair_rms=float(np.sqrt(total)), rms=np.sqrt(squares).tolist(),
                panel_norm=float(np.sqrt(np.mean(np.sum(modes[sl] ** 2, axis=1)))))


def motion(verify):
    report, signals = {}, {}
    for a, b, scale in [(2, 0, 0)] + [(i, j, 100) for i, j in CONFIGS]:
        opened = load(a, b, scale, "open", verify)
        closed = load(a, b, scale, "damped", verify)
        if not scale:
            assert not opened[:, 1:].any()
            np.testing.assert_array_equal(opened, closed)
            continue
        mean, diff = opened[:, 1:3].T
        assert bool(diff.any()) == bool(a)
        # Only the bridge and the acoustic output need band isolation.
        # Twice the C4 fundamental is the C5 fundamental.
        x = np.array([mean + diff, mean - diff, mean, diff,
                      isolate(opened[:, 3], 2), isolate(opened[:, 0] - closed[:, 0], 2)])
        signals[a, b] = x
        pairs = []
        for t, u in EVENTS:
            low, high = [snapshot(x, opened[:, 4:], time) for time in (t, u)]
            change = np.round(20 * np.log10(np.array(high["rms"])[[2, 4, 5]] /
                                            np.array(low["rms"])[[2, 4, 5]]), 2).tolist()
            if a:
                assert low["correlation"] < -.9 and low["common_pct"] < 10
                assert high["pair_rms"] < low["pair_rms"]
                assert min(change) > 0 and high["panel_norm"] > low["panel_norm"]
            else:
                assert low["common_pct"] == 100 and max(change) < 0
            pairs.append(dict(valley=low, later=high, change_db=change))
            print(a, b, t, low["phase_deg"], low["common_pct"], high["common_pct"], change)
        report[f"{a}-{b}"] = pairs
    return report, signals


def strikes():
    report, direct = {}, {}
    for tick in TICKS:
        x = read(f"motion/strike-{tick}", 6 * RATE)
        times, level = band(x, 72, 1)
        level -= level[times <= .30].max()
        slope = np.diff(level)
        lows = np.flatnonzero((slope[:-1] < 0) & (slope[1:] >= 0)) + 1
        highs = np.flatnonzero((slope[:-1] > 0) & (slope[1:] <= 0)) + 1
        turns = []
        for i in lows:
            later = highs[highs > i]
            if times[i] < .30 or not later.size:
                continue
            j = later[0]
            if level[j] - level[i] >= 1:
                turns.append(dict(dip=float(times[i]), peak=float(times[j]),
                                  gain_db=round(float(level[j] - level[i]), 2),
                                  peak_db=round(float(level[j]), 2)))
        counts = {str(db): sum(t["peak_db"] >= -db for t in turns) for db in (35, 40, 45)}
        report[str(tick / 4)] = dict(turns=turns, counts=counts)
        direct[tick] = x
        print(tick / 4, counts, turns)
    assert not report["0.0"]["turns"]
    assert report["1.5"]["counts"]["40"] == 1 and report["2.0"]["counts"]["40"] == 2
    return report, direct


def pack(report, signals, direct):
    from pack_unison import compress_pcm
    from scipy.signal import resample_poly

    dest = Path("results/listening/motion")
    dest.mkdir(parents=True, exist_ok=True)
    index = {}

    def group(name, rows):
        pcm, values = [], []
        for x, gain, value in rows:
            y = resample_poly(x, 1, 2) * gain
            fade = np.linspace(0., 1., 240)
            y[:240] *= fade
            y[-240:] *= fade[::-1]
            assert 0 < abs(y).max() < .98, name
            pcm.append(np.rint(y * 32767).astype("<i2"))
            values.append(value)
        (dest / f"{name}.bin").write_bytes(compress_pcm(np.concatenate(pcm)))
        index[name] = dict(length=pcm[0].size, values=values)

    for i, start in enumerate((.4, 1.9)):
        sl = slice(round(start * RATE), round((start + 1.2) * RATE))
        gains = ([1., 1., 1., 1., 640., 88.], [8., 8., 8., 8., 6400., 880.])[i]
        for a in (0, 2):
            values = report["motion"][f"{a}-0"][i]
            low, high = values["valley"], values["later"]
            rows = []
            for j in (5, 0, 1, 2, 3, 4):
                if not a and j == 3:
                    continue  # identical strings, zero half-difference
                db = round(float(20 * np.log10(high["rms"][j] / low["rms"][j])), 2)
                rows.append((signals[a, 0][j, sl], gains[j], db))
            name = f"dip{i}-{a}"
            group(name, rows)
            index[name].update(start=start, times=EVENTS[i], phase=low["phase_deg"],
                               common=low["common_pct"], later=high["common_pct"])
    for name, ticks in (("gentle", (0, 5, 6, 8)), ("steps", (2, 3, 4, 7))):
        rows = []
        for tick in ticks:
            r = report["direct"][str(tick / 4)]
            rows.append((direct[tick], 7., dict(cents=tick / 4,
                         dips=[t["dip"] for t in r["turns"] if t["peak_db"] >= -40])))
        group(name, rows)
    (dest / "index.js").write_text("const MOTION = " + json.dumps(index, allow_nan=False) + ";\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--verify-receiver", action="store_true", help="compare EXP17 unobserved renders")
    parser.add_argument("--pack", action="store_true")
    args = parser.parse_args()
    measured, signals = motion(args.verify_receiver)
    beats, direct = strikes()
    report = dict(motion=measured, direct=beats)
    (ROOT / "summary.json").write_text(json.dumps(report, indent=2, allow_nan=False) + "\n")
    if args.pack:
        pack(report, signals, direct)
