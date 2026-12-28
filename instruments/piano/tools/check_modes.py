"""EXP-PNO-22–24. Run from instruments/piano after the climate example."""
import argparse
import json
from pathlib import Path

import numpy as np

from check_climate import pack
from check_coupled import RATE, read
from check_panel import metrics

ROOT = Path("results/climate")
DEST = Path("results/listening/modes")
NOTES = (60, 69, 71, 72, 73, 84)
HZ = (108, 181, 242, 288, 371, 481, 565, 765, 1140)
BASE = "50-base"
SHARED = {BASE: "50-0", "30-all": "30-freq", "70-all": "70-freq"}
SCENES = (BASE, "30-all", "70-all", "70-one-481", "70-one-565")
FIELDS = ("early", "late", "fixed")


def capture(folder, name, key, verify=False):
    def load(tag, length):
        x = read(f"climate/{folder}/{name}-{tag}", length)
        if verify and name in SHARED:
            ref = read(f"climate/panel/{SHARED[name]}-{tag}", length)
            np.testing.assert_array_equal(x, ref)
        return x

    count = 7 * RATE // 2
    ring = load("lift", count) - load("damped", count)
    held = load("held" if folder == "register" else "c5", 8 * RATE)
    return metrics(ring, held, key), ring[RATE // 2:], held


def entry(row, base):
    return dict(late=round(row["late"] - base["late"], 3), fixed=round(row["fixed"], 2),
                gain=None if row["gain"] is None else round(row["gain"], 2), dip=row["dip"])


def modes(index, args):
    rows = {}
    names = [BASE]
    for rh in (30, 70):
        names.append(f"{rh}-all")
        names.extend(f"{rh}-{kind}-{hz}" for kind in ("one", "keep") for hz in (*HZ, "pair"))
    for name in names:
        row, ring, held = capture("modes", name, 72, args.verify_previous)
        rows[name] = row
        index[name] = entry(row, rows[BASE])
        if args.pack and name not in SHARED:
            pack(name, "ring", ring, 96, DEST)
            pack(name, "c5", held, 8, DEST)
    contrasts = {}
    for rh in (30, 70):
        full = rows[f"{rh}-all"]
        effects = {}
        for hz in (*HZ, "pair"):
            one = rows[f"{rh}-one-{hz}"]
            keep = rows[f"{rh}-keep-{hz}"]
            effects[hz] = {}
            for k in FIELDS:
                first = one[k] - rows[BASE][k]
                last = full[k] - keep[k]
                effects[hz][k] = dict(first=first, last=last, interaction=last - first)
            print(rh, hz, *(round(effects[hz][k][pos], 4)
                            for k in ("late", "fixed") for pos in ("first", "last")))
        pair = {k: effects["pair"][k]["first"] - effects[481][k]["first"] -
                effects[565][k]["first"] for k in FIELDS}
        contrasts[rh] = dict(effects=effects, pair_interaction=pair)
        for order in ("first", "last"):
            assert max(HZ, key=lambda hz: abs(effects[hz]["late"][order])) == 481
        assert abs(full["late"] - rows[BASE]["late"]) > 1
    return dict(rows=rows, contrasts=contrasts)


def register(index, shared, export):
    rows = {}
    for key in NOTES:
        result = rows[key] = {}
        for scene in SCENES:
            if key == 72:
                result[scene] = shared[scene]
                continue
            rh, *tags = scene.split("-")
            name = f"{key}-{rh}-{tags[-1] if len(tags) > 1 else 0}"
            row, ring, held = capture("register", name, key)
            result[scene] = row
            index[name] = entry(row, result[BASE])
            if export:
                pack(name, "ring", ring, 96, DEST)
                pack(name, "c5", held, 8, DEST)
        print(key, "late", [round(r["late"] - result[BASE]["late"], 3) for r in result.values()],
              "gain", [round(r["gain"], 2) if r["gain"] else None for r in result.values()])
    return rows


def releases(index, export):
    rows = {}
    for rh, shared in [(50, BASE), (30, "30-all"), (70, "70-all")]:
        prefix = f"climate/release/{rh}-"
        held = read(f"climate/modes/{shared}-c5", 8 * RATE)[:4 * RATE]
        takes = {"held": held}
        rows[rh] = {}
        for tag, start in [("short", .2), ("dip", 2.75), ("peak", 3.1), ("shallow", .1),
                           ("half", .1), ("pedal", .1), ("repeat", .2)]:
            x = takes[tag] = read(prefix + tag, 4 * RATE)
            n = round(start * RATE)
            np.testing.assert_array_equal(x[:n], held[:n])
            assert np.any(x[n:] != held[n:])
            if export:
                pack(str(rh), tag, x, 8, DEST)
        n = round(.32 * RATE)
        np.testing.assert_array_equal(takes["short"][:n], takes["repeat"][:n])
        assert np.any(takes["repeat"][n:] != takes["short"][n:])
        for tag, x in takes.items():
            def db(a, b):
                return float(10 * np.log10(np.mean(x[round(a*RATE):round(b*RATE)]**2)))
            row = rows[rh][tag] = dict(early=db(.35, .50), dip=db(2.9, 3.05), late=db(3.3, 3.6))
            index[f"{rh}-{tag}"] = {k: round(v, 1) for k, v in row.items()}
        print(rh, {tag: round(row["dip"], 1) for tag, row in rows[rh].items()})
    return rows


def concert_pitch(index, shared, export, verify):
    from check_climate import peak
    result = {}
    for rh, ref in [(50, BASE), (30, "30-all"), (70, "70-all")]:
        for pitch in (440, 442):
            name = f"{pitch}-{rh}"
            x = read(f"climate/pitch/{name}-a4", 4 * RATE)
            measured = peak(x, pitch)
            assert abs(measured - pitch) < .5
            if verify and name == "440-50":
                np.testing.assert_array_equal(x, read("climate/ref-a4", 4 * RATE))
            if export and name != "440-50":
                pack(name, "a4", x, 8, DEST)
            if pitch == 440:
                row = shared[ref]
            else:
                row, ring, held = capture("pitch", name, 72)
                if export:
                    pack(name, "ring", ring, 96, DEST)
                    pack(name, "c5", held, 8, DEST)
            index[name] = entry(row, shared[ref])
            index[name]["a4"] = round(measured, 2)
            result[name] = dict(a4=measured, c5=row)
            print(name, index[name])
        ratio = result[f"442-{rh}"]["a4"] / result[f"440-{rh}"]["a4"]
        assert abs(1200 * np.log2(ratio / (442 / 440))) < .3
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--verify-previous", action="store_true")
    parser.add_argument("--pack", action="store_true")
    parser.add_argument("--through", type=int, choices=[22, 23, 24, 26], default=26)
    args = parser.parse_args()
    index = {}
    if args.pack:
        DEST.mkdir(parents=True, exist_ok=True)
    report = modes(index, args)
    if args.through >= 23:
        report["register"] = register(index, report["rows"], args.pack)
    if args.through >= 24:
        report["release"] = releases(index, args.pack)
    if args.through >= 26:
        report["concert"] = concert_pitch(index, report["rows"], args.pack, args.verify_previous)
    (ROOT / "modes" / "report.json").write_text(json.dumps(report, indent=2, allow_nan=False) + "\n")
    if args.pack:
        (DEST / "index.js").write_text("const MODES22 = " + json.dumps(index, allow_nan=False) + ";\n")


if __name__ == "__main__":
    main()
