"""EXP-PNO-21. Full factorial on soundboard mass, stiffness and damping ratio."""
import argparse
import json
from pathlib import Path

import numpy as np

from check_climate import pack, peak
from check_coupled import RATE, read
from check_tuning import TIMES, describe, levels, frequency

ROOT = Path("results/climate/panel")
DEST = Path("results/listening/panel")
FACTORS = {1: "mass", 2: "stiffness", 4: "loss"}
BASE = "50-0"


def measure(name, verify, export):
    clips = {tag: read(f"climate/panel/{name}-{tag}", n)
             for tag, n in (("lift", 168000), ("damped", 168000), ("c5", 384000))}
    old = {BASE: "ref", "30-7": "dry96-panel", "70-7": "humid96-panel"}
    if verify and name in old:
        for tag, x in clips.items():
            before = "open" if name == BASE and tag == "lift" else tag
            np.testing.assert_array_equal(x, read(f"climate/{old[name]}-{before}", len(x)))
    ring = clips["lift"] - clips["damped"]
    c5 = clips["c5"]
    if export and name != BASE:
        pack(name, "ring", ring[24000:], 96, DEST)
        pack(name, "c5", c5, 8, DEST)
    return metrics(ring, c5, 72)


def metrics(ring, held, key):
    level = levels(held, key, 0)
    tail = describe(level)
    events = [e for e in tail["events"] if e["db"] >= -40]
    # The same two instants for all takes, independent of threshold crossings.
    fixed = float(level[TIMES == 3.10][0] - level[TIMES == 2.74][0])

    def rms(start):
        power = np.mean(ring[start:start + RATE] ** 2)
        assert power > 0
        return float(10 * np.log10(power))

    return dict(early=rms(24000), late=rms(72000), fixed=fixed, hz=peak(held, frequency(key)),
                dip=events[0]["dip"] if events else None, gain=events[0]["gain"] if events else None,
                meets=tail["meets"], counts=tail["counts"], events=tail["events"])


def contrasts(y):
    """Signed on-minus-off differences in dB, averaged over other selectors."""
    out = {}
    for group in range(1, 8):
        label = "+".join(k for bit, k in FACTORS.items() if bit & group)
        signs = [(-1) ** ((group & ~mask).bit_count()) for mask in range(8)]
        out[label] = sum(v * s for v, s in zip(y, signs)) / 2 ** (3 - group.bit_count())
    # In a balanced cube the diagonal difference cancels all two-way terms.
    diagonal = sum(out[k] for k in FACTORS.values()) + out["mass+stiffness+loss"] / 4
    np.testing.assert_allclose(diagonal, y[7] - y[0], atol=1e-10)
    return out


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--verify-previous", action="store_true")
    parser.add_argument("--pack", action="store_true")
    args = parser.parse_args()
    if args.pack:
        DEST.mkdir(parents=True, exist_ok=True)
    rows, report = {}, {}
    factorial = [f"{rh}-{mask}" for rh in (30, 70) for mask in range(1, 8)]
    matched = [f"{rh}-{coord}" for rh in (30, 70) for coord in ("mass", "freq")]
    for name in [BASE] + factorial + matched:
        row = rows[name] = measure(name, args.verify_previous, args.pack)
        row["shift"] = float(1200 * np.log2(row["hz"] / rows[BASE]["hz"]))
        print(name, *(round(row[k], 3) for k in ("early", "late", "fixed", "shift")),
              None if row["gain"] is None else round(row["gain"], 3), row["counts"], row["meets"])
    for rh in (30, 70):
        cube = [rows[BASE]] + [rows[f"{rh}-{i}"] for i in range(1, 8)]
        report[rh] = {}
        for key in ("early", "late", "fixed"):
            effects = contrasts([row[key] for row in cube])
            report[rh][key] = effects
            print(rh, key, {k: round(v, 3) for k, v in effects.items()})

    # Compare humidity endpoints on the same scale, before rounding.
    span = {str(tag): {k: rows[f"70-{tag}"][k] - rows[f"30-{tag}"][k]
                       for k in ("early", "late", "fixed")}
            for tag in [*range(1, 8), "mass", "freq"]}
    for metric in ("late", "fixed"):
        assert 0 < span["mass"][metric] < span["freq"][metric] < span["3"][metric]
    assert rows[BASE]["meets"] and rows["30-7"]["gain"] is None and rows["70-7"]["gain"] > 5
    assert rows["30-7"]["late"] < rows[BASE]["late"] < rows["70-7"]["late"]
    assert all(abs(row["shift"]) < 1 for row in rows.values())
    (ROOT / "report.json").write_text(json.dumps(dict(rows=rows, contrasts=report, wet_minus_dry=span),
                                                 allow_nan=False, indent=2) + "\n")
    if args.pack:
        # Reuse the EXP20 neutral tracks in the listening room.
        meta = {k: dict(late=round(r["late"] - rows[BASE]["late"], 2),
                        fixed=round(r["fixed"], 2), dip=r["dip"],
                        gain=round(r["gain"], 2) if r["gain"] is not None else None)
                for k, r in rows.items()}
        (DEST / "index.js").write_text("const PANEL21 = " + json.dumps(meta) + ";\n")


if __name__ == "__main__":
    main()
