"""EXP-PNO-20. Analyse dry output independently of the predicted center frequency."""
import argparse
import csv
import json
from pathlib import Path

import numpy as np

from check_coupled import RATE, read
from check_receiver import dips, rms
from check_tuning import describe, levels

ROOT = Path("results/climate")
DEST = Path("results/listening/climate")
PREVIOUS = dict(a4="tuning/69-87-200", c5="tuning/72-87-154",
                open="receiver/72-2-2-100-open", damped="receiver/72-2-2-100-damped",
                neighbor="receiver/73-2-2-100-open")


def peak(x, center):
    # Resolve the early composite peak, not the two individual strings.
    y = x[RATE // 10:13 * RATE // 20]
    n = 262144
    mag = abs(np.fft.rfft(y * np.hanning(len(y)), n))
    lo, hi = (round((center + d) * n / RATE) for d in (-10, 10))
    i = lo + np.argmax(mag[lo:hi])
    assert lo < i < hi - 1
    a, b, c = np.log(mag[i-1:i+2])
    return float((i + .5 * (a - c) / (a - 2*b + c)) * RATE / n)


def vibration(name, time):
    raw = np.fromfile(ROOT / f"{name}-motion.f32", "<f4").reshape(168000, 3)
    assert np.isfinite(raw).all() and not raw[:576].any()
    i = round(time * RATE)
    mean, diff, contact = raw[i-1440:i+1440].astype(float).T
    w = np.hanning(len(mean)) * np.exp(-2j * np.pi * 523.25113 * np.arange(len(mean)) / RATE)
    phase = abs(np.angle(((mean + diff) @ w) * np.conj((mean - diff) @ w), deg=True))
    return dict(phase=round(float(phase), 2), contact_rms=float(np.sqrt(np.mean(contact**2))))


def pack(name, tag, x, gain, dest=DEST):
    from scipy.signal import resample_poly
    from pack_unison import compress_pcm

    y = resample_poly(x, 1, 2) * gain
    y[:240] *= np.linspace(0, 1, 240)
    y[-960:] *= np.linspace(1, 0, 960)
    assert np.max(abs(y)) < .95
    pcm = np.rint(y * 32767).astype("<i2")
    (dest / f"{name}-{tag}.bin").write_bytes(compress_pcm(pcm))


def controls(name, reference_hz):
    measures = {}
    for component in ("strings", "panel"):
        base = f"climate/{name}-{component}-"
        ring = read(base + "lift", 168000) - read(base + "damped", 168000)
        c5 = read(base + "c5", 384000)
        shift = float(1200 * np.log2(peak(c5, 523.25113) / reference_hz))
        tail = describe(levels(c5, 72, 0))
        gains = [round(e["gain"], 2) for e in tail["events"] if e["db"] >= -40]
        measures[component] = dict(late=rms(ring[72000:120000]), c5_shift=round(shift, 3),
                                   gains=gains, meets=tail["meets"])
    print(name, measures)
    assert abs(measures["strings"]["c5_shift"]) > abs(measures["panel"]["c5_shift"])
    return measures


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--verify-previous", action="store_true")
    parser.add_argument("--controls", action="store_true")
    parser.add_argument("--pack", action="store_true")
    args = parser.parse_args()
    if args.pack:
        DEST.mkdir(parents=True, exist_ok=True)
    results = {}
    with (ROOT / "state.csv").open() as file:
        rows = list(csv.DictReader(file))
    assert len(rows) == 11 and rows[0]["name"] == "ref"
    for row in rows:
        name = row.pop("name")
        data = {k: float(v) for k, v in row.items()}
        results[name] = data
        clips = {tag: read(f"climate/{name}-{tag}", {"a4": 192000, "c5": 384000}.get(tag, 168000))
                 for tag in PREVIOUS}
        if name == "ref" and args.verify_previous:
            for tag, old in PREVIOUS.items():
                previous = np.fromfile(f"results/{old}.f32", "<f4")
                np.testing.assert_array_equal(clips[tag], previous[:len(clips[tag])])
        for tag, hz in (("a4", 440), ("c5", 523.25113)):
            freq = data[tag + "_hz"] = peak(clips[tag], hz)
            change = float(1200 * np.log2(freq / results["ref"][tag + "_hz"]))
            data[tag + "_shift"] = round(change, 3)
            assert change * data[tag] > 0 or name == "ref"
        data["fundamental"] = describe(levels(clips["c5"], 72, 1))
        tail = describe(levels(clips["c5"], 72, 0))
        audible = [e for e in tail["events"] if e["db"] >= -40]
        data["gain"] = round(audible[0]["gain"], 2) if audible else None
        data["dip"] = audible[0]["dip"] if audible else None
        data.update(returns=tail["counts"], events=tail["events"], meets=tail["meets"])
        ring = clips["open"] - clips["damped"]
        neighbor = clips["neighbor"] - clips["damped"]
        early = slice(24000, 72000)
        data.update(early=rms(ring[early]), late=rms(ring[72000:120000]), neighbor=rms(neighbor[early]))
        assert data["early"] > data["neighbor"] + 20
        troughs = data["troughs"] = dips(ring, 72, 1)
        data["motion"] = [vibration(name, t["dip"]) for t in troughs[:2]]
        assert len(troughs) >= 2 and all(m["phase"] > 150 and m["contact_rms"] > 0
                                         for m in data["motion"])
        print(name, data["a4_shift"], data["c5_shift"], data["early"], data["late"],
              tail["counts"], tail["meets"], [(t["dip"], m["phase"]) for t, m in zip(troughs, data["motion"])])
        if args.pack:
            pack(name, "a4", clips["a4"], 8)
            pack(name, "c5", clips["c5"], 8)
            pack(name, "ring", ring[24000:], 96)
    np.testing.assert_array_equal(read("climate/combined-isolated", 168000),
                                  read("climate/combined-closed", 168000))
    assert results["ref"]["meets"]
    assert results["dry96"]["returns"][1] == 0 and results["humid96"]["gain"] > 3
    assert results["warm30"]["a4_shift"] < results["warm24"]["a4_shift"] < 0
    assert results["cold30"]["a4_shift"] > results["cold24"]["a4_shift"] > 0
    assert results["dry96"]["a4_shift"] < results["dry2"]["a4_shift"] < 0
    assert results["humid96"]["a4_shift"] > results["humid2"]["a4_shift"] > 0
    assert results["returned"]["a4_shift"] > results["combined"]["a4_shift"] > 0
    assert results["dry96"]["late"] < results["ref"]["late"] < results["humid96"]["late"]
    if args.controls:
        for name in ("dry96", "humid96"):
            results[name]["controls"] = controls(name, results["ref"]["c5_hz"])
    report = json.dumps(results, indent=2, allow_nan=False)
    (ROOT / "report.json").write_text(report + "\n")
    if args.pack:
        keys = "air rh hours wire plate board mc a4_shift c5_shift early late panel565".split()
        small = {name: {k: round(d[k], 2) for k in keys} for name, d in results.items()}
        for name, data in results.items():
            small[name].update(gain=data["gain"], dip=data["dip"])
        (DEST / "index.js").write_text("const CLIMATE = " + json.dumps(small) + ";\n")


if __name__ == "__main__":
    main()
