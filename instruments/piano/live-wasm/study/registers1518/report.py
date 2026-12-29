"""Rebuild the register and decay comparisons from windowed measurements."""

import csv
from math import isfinite
from pathlib import Path
from statistics import mean

root = Path(__file__).resolve().parent
keys = range(47, 82)
velocities = (38, 76, 115)
groups = {
    "C3-F#3": (48, 54),
    "G3-B3": (55, 59),
    "C4-A#4": (60, 70),
    "B4-C#5": (71, 73),
    "D5-G5": (74, 79),
    "G#5-A5": (80, 81),
}
models = ("1512", "pilot", "wide", "1518")


def read(name):
    with (root / (name + ".csv")).open() as src:
        return list(csv.DictReader(src))


def write(name, cols, rows):
    with (root / (name + ".csv")).open("w") as stream:
        out = csv.writer(stream, lineterminator="\n")
        out.writerow(cols.split())
        out.writerows(rows)


def compare():
    rows = [
        r for f in ("baseline", "pilot", "wide", "candidate", "paths") for r in read(f)
    ]
    data = {
        (r["model"], int(r["key"]), int(r["v"])): {
            c: float(x) for c, x in list(r.items())[3:]
        }
        for r in rows
    }
    expected = {(m, k, v) for m in (*models, "ref") for k in keys for v in velocities}
    expected |= {
        (m, k, 76)
        for m in ("pickupBand", "bridgeBand")
        for k in (48, 49, 53, 54, 60, 63, 66, 69, 70, 74, 76, 78)
    }
    assert len(rows) == len(data) and data.keys() == expected
    for (_, k, _), a in data.items():
        assert all(map(isfinite, a.values()))
        assert (
            0 <= a["onset"] <= 1
            and abs(a["peak"] / (440 * 2 ** ((k - 69) / 12)) - 1) < 0.05
        )
    cols = [
        "onset",
        "edge",
        "high",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "h7",
        "h8",
        "h9",
        "h10",
        "body",
        "late",
        "tail",
    ]
    errors = {
        p: {c: round(r[c] - data["ref", p[1], p[2]][c], 6) for c in cols}
        for p, r in data.items()
        if p[0] != "ref"
    }
    write(
        "errors",
        "model key v " + " ".join(cols),
        [[*p, *row.values()] for p, row in errors.items()],
    )
    table = []
    for model in models:
        for label, (lo, hi) in groups.items():
            for v in (0, *velocities):
                group = [
                    r
                    for (m, key, strike), r in errors.items()
                    if m == model and lo <= key <= hi and (v == 0 or v == strike)
                ]
                table.append(
                    [
                        model,
                        label,
                        v or "all",
                        len(group),
                        *[
                            round(
                                mean(abs(r[c]) for r in group for c in name.split()), 5
                            )
                            for name in (
                                "onset",
                                "edge",
                                "high",
                                "h2 h3 h4",
                                "h5 h6 h7",
                                "h8 h9 h10",
                                "body",
                                "late",
                                "tail",
                            )
                        ],
                    ]
                )
    write(
        "summary",
        "model keys v n onset edge high h2_4 h5_7 h8_10 body late tail",
        table,
    )


def decay():
    rows = [
        r
        for f in ("decay", "spacing", "pilot_ring", "wide_ring", "after")
        for r in read(f)
    ]
    curves = {
        (r["model"], int(r["key"]), r["condition"]): [
            float(r[f"t{t}"]) for t in range(100, 2101, 100)
        ]
        for r in rows
    }
    expected = {(m, k, "held") for m in ("ref", *models) for k in range(74, 82)}
    expected |= {
        (m, k, c) for m in models for k in (77, 78, 79) for c in ("pedal", "released")
    }
    expected |= {
        ("tailSpacing", k, c)
        for k in (77, 78, 79)
        for c in ("0.6", "0.8", "1.2", "1.5", "2")
    }
    assert len(curves) == len(rows) and curves.keys() == expected
    table = []
    for (m, k, c), y in curves.items():
        assert y[0] == 0 and all(map(isfinite, y))
        ref = curves["ref", k, "held"]
        mae = (
            round(mean(abs(a - b) for a, b in zip(y[1:], ref[1:], strict=True)), 5)
            if c not in ("pedal", "released")
            else ""
        )
        table.append([m, k, c, mae, y[6], y[9], y[18], y[20], min(y[13:])])
    write("tails", "model key condition mae t700 t1000 t1900 t2100 min1400_2100", table)
    return curves


if __name__ == "__main__":
    compare()
    from plot import plot

    plot(decay())
