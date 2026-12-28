"""EXP27–32. Offline analysis of the reciprocal octave probes and decay trials."""
import argparse
import json
from pathlib import Path

import numpy as np

from check_climate import pack
from check_coupled import RATE, read
from check_modes import HZ
from check_tuning import VELOCITIES, describe, frequency, levels

ROOT = Path("results/climate")
DEST = Path("results/listening/reversal")
ENV = (50, 30, 70)
BASE = "50-base"
LOSS = {60: [(185, 0, 110), (175, 0, 140)], 84: [(85, 105, 270), (75, 70, 210), (80, 90, 240)]}


def db(power):
    assert power > 0 and np.isfinite(power)
    return float(10 * np.log10(power))


def sound(path):
    return tuple(read(f"climate/{path}-{tag}", 168000) for tag in ("lift", "damped"))


def response(key, y):
    early = y[24000:72000]
    late = y[72000:120000]
    # Hann-weighted power fractions; neither fraction is a string stem.
    spectrum = abs(np.fft.rfft(late * np.hanning(RATE))) ** 2
    bins = np.arange(len(spectrum))

    def fraction(n):
        return float(spectrum[abs(bins - n * frequency(key)) < 20].sum() / spectrum.sum())
    return dict(early=db(np.mean(early**2)), late=db(np.mean(late**2)),
                fundamental=fraction(1), second=fraction(2))


def movement(key, rh):
    result = {}
    for tag in ("driven", "seed", "free"):
        e = np.fromfile(ROOT / f"paths/{key}-{rh}-{tag}.f64", "<f8")
        assert e.size == 3501 and np.isfinite(e).all() and np.min(e) >= 0
        if tag == "free":
            np.testing.assert_array_equal(e, np.fromfile(ROOT / f"paths/{key}-50-free.f64", "<f8"))
        result[tag] = {ms: db(e[ms-25:ms+25].mean()) for ms in (200, 500, 1500, 2000, 2500)}
    return result


def analyse(key, export, verify):
    rows, effects, energy, force = {}, {}, {}, {}

    def add(name, pair, reuse=False):
        y = pair[0] - pair[1]
        row = rows[name] = response(key, y)
        if export and not reuse:
            pack(f"{key}-{name}", "ring", y[24000:], 96, DEST)
        return row

    for rh in ENV:
        names = [BASE] if rh == 50 else [f"{rh}-all"] + [
            f"{rh}-{action}-{hz}" for action in ("one", "keep") for hz in HZ]
        for name in names:
            folder = "modes" if key == 72 else "reversal"
            clips = sound(f"{folder}/{name}")
            reuse = key == 72 or name in (BASE, "30-all", "70-all", "70-one-481", "70-one-565")
            if key == 84 and reuse and verify:
                mode = name.split("-")[-1] if "one" in name else "0"
                prev = sound(f"register/84-{rh}-{mode}")
                for x, y in zip(clips, prev):
                    np.testing.assert_array_equal(x, y)
            add(name, clips, reuse)

        full = rows[names[0]]
        if rh != 50:
            effect = effects[rh] = {}
            for hz in HZ:
                one = rows[f"{rh}-one-{hz}"]["late"] - rows[BASE]["late"]
                last = full["late"] - rows[f"{rh}-keep-{hz}"]["late"]
                effect[hz] = dict(one=one, last=last, interaction=last-one)
            for order in ("one", "last"):
                assert max(HZ, key=lambda hz: abs(effect[hz][order])) == {72: 481, 84: 1140}[key]
        for tag in ("first", "higher", "source"):
            variant = add(f"{rh}-{tag}", sound(f"paths/{key}-{rh}-{tag}"))
            delta = abs(variant["late"] - full["late"])
            if tag == "first":
                assert delta < .1
            else:
                assert full["late"] - variant["late"] > 17
        assert full["fundamental"] > .98
        energy[rh] = movement(key, rh)
        force[rh] = {"440-112": full}
        for a4, v in [(440, 40), (440, 87), (440, 120), (442, 112)]:
            tag = f"{a4}-{v}"
            clips = sound(f"strength/{key}-{rh}-{tag}")
            shared = key == 72 and a4 == 442
            if verify and shared:
                for x, y in zip(clips, sound(f"pitch/442-{rh}")):
                    np.testing.assert_array_equal(x, y)
            force[rh][tag] = add(f"{rh}-{tag}", clips, shared)

    direction = 1 if key == 72 else -1
    for tag in force[50]:
        change = [force[h][tag]["late"] - force[50][tag]["late"] for h in (30, 70)]
        print(key, tag, *(round(x, 3) for x in change))
        assert direction * change[0] < 0 < direction * change[1]
    initial = energy[70]["driven"][200] - energy[30]["driven"][200]
    assert direction * initial < 0
    for tag in ("driven", "seed"):
        delta = energy[70][tag][2000] - energy[30][tag][2000]
        print(key, tag, "wet minus dry, 2s", round(delta, 3))
        assert direction * delta > 0
    return dict(rows=rows, effects=effects, energy=energy)


def tune(export):
    rows = {}
    for key in (60, 69, 72, 84):
        for v in VELOCITIES:
            def measure(name, path, reuse=None):
                x = read(path, 8 * RATE)
                row = describe(levels(x, key, 0))
                rows[f"{key}-{v}-{name}"] = row
                if export and not reuse:
                    pack(f"{key}-{v}-{name}", "held", x, 8, DEST)
                return row
            if key in LOSS:
                for i, (spread, a, b) in enumerate(LOSS[key]):
                    prefix = f"{key}-{v}-{spread}"
                    measure(f"control{i}", f"tuning/{prefix}")
                    d = measure(f"test{i}", f"climate/loss/{prefix}-{a}-{b}-held")
                    assert d["meets"]
                base = rows[f"{key}-{v}-test0"]
            else:
                spread = 154 if key == 72 else {40: 60, 87: 85, 120: 100}[v]
                base = measure("test0", f"tuning/{key}-{v}-{spread}", key == 72 and v == 87)
            assert base["meets"]
            for rh, pitch in ((30, 440), (70, 440), (50, 442)):
                measure(str(rh), f"climate/validate/{key}-{v}-{rh}-{pitch}-held")
            print(key, v, "base, dry, wet, 442", [
                rows[f"{key}-{v}-{tag}"]["meets"] for tag in ("test0", "30", "70", "50")])
    for tag in ("test0", "30", "70", "50"):
        group = [r for name, r in rows.items() if name.endswith("-" + tag)]
        assert len(group) == 12
        print(tag, sum(r["meets"] for r in group), "of", len(group))
    return rows


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--pack", action="store_true")
    parser.add_argument("--verify-previous", action="store_true")
    parser.add_argument("--octaves-only", action="store_true")
    args = parser.parse_args()
    if args.octaves_only and args.pack:
        parser.error("packing requires the full set")
    if args.pack:
        DEST.mkdir(parents=True, exist_ok=True)
    report = {k: analyse(k, args.pack, args.verify_previous) for k in [72, 84]}
    data = {}
    for key, group in report.items():
        data[key] = {name: [round(row[k], 4) for k in ("early", "late")]
                     for name, row in group["rows"].items()}
    if not args.octaves_only:
        report["tuning"] = tune(args.pack)
        data["tuning"] = {}
        for name, row in report["tuning"].items():
            valid = [e for e in row["events"] if e["db"] >= -40]
            data["tuning"][name] = dict(ok=row["meets"], dips=[e["dip"] for e in valid],
                                       gain=round(valid[0]["gain"], 2) if len(valid) == 1 else None)
    filename = "octaves.json" if args.octaves_only else "report.json"
    (ROOT / "reversal" / filename).write_text(json.dumps(report, indent=2, allow_nan=False) + "\n")
    if args.pack:
        (DEST / "index.js").write_text("const REVERSAL = " + json.dumps(data, allow_nan=False) + ";\n")


if __name__ == "__main__":
    main()
