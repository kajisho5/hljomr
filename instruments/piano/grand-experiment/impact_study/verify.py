"""Independent arithmetic and consistency checks. No audio, VST or SciPy needed."""

import csv
import math
import sys
from pathlib import Path
from statistics import mean

data = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent / "tables"


def read(tag):
    with (data / (tag + ".csv")).open(encoding="utf-8-sig") as f:
        return list(csv.DictReader(f))


def idx(q):
    return int(q["key"]), int(q["gap"]), q["model"]


def close(a, b, tol=1e-7):
    assert abs(float(a) - float(b)) < tol, (a, b)


def unique(rows, n):
    out = {idx(q): q for q in rows}
    assert len(out) == len(rows) == n
    return out


def check(q):
    z = 10 ** ((float(q["r"]) - float(q["y"])) / 20)
    expected = 1 + z * z + 2 * z * float(q["cor"])
    close(q["delta"], 10 * math.log10(expected))
    close(q["cross"], 10 * math.log10(expected / (1 + z * z)))


def run():
    rows = unique(read("Long"), 76)
    for i, q in unique(read("Brake"), 38).items():
        if i in rows:
            assert q == rows[i]
        rows[i] = q
    more = unique(read("Extra"), 50)
    assert not rows.keys() & more.keys()
    rows.update(more)
    for q in rows.values():
        check(q)
    assert len(rows) == 145
    for name in ("train", "test"):
        for q in read("third-" + name):
            u = rows[int(q["key"]), int(q["gap"]), "Pt"]
            for a, b in zip(
                [
                    "correlation",
                    "totalOverPrev",
                    "cross_dB",
                    "prevOverFirst",
                    "incrementOverFirst",
                ],
                ["cor", "delta", "cross", "y", "r"],
            ):
                close(q[a], u[b], 1e-10)
    for name, n in [("Pilot", 132), ("Fork", 32)]:
        for i, q in unique(read(name), n).items():
            check(q)
            if i in rows:
                close(q["delta"], rows[i]["delta"])
    work = {}
    for q in read("Work"):
        close(q["work_mJ"], float(q["baseline_mJ"]) + float(q["increment_mJ"]))
        part = work.setdefault((idx(q), q["hit"]), {})
        assert q["wire"] not in part
        part[q["wire"]] = float(q["work_mJ"])
    assert len(work) == 114
    for (i, h), part in work.items():
        assert len(part) == 3
        close(sum(part.values()), rows[i]["work" + h], 6e-7)
    assert len(read("Shift")) == 15
    for q in read("Shift"):
        check(q)
        if float(q["shift_mm"]) == 0:
            close(q["delta"], rows[int(q["key"]), int(q["gap"]), "Full"]["delta"])
    rates = read("Rates")
    assert len(rates) == 24
    for q in rates:
        check(q)
        if int(q["rate"]) == 48000:
            close(q["delta"], rows[idx(q)]["delta"])
    cols = [
        "delta",
        "cross",
        "y",
        "r",
        "onset",
        "early_angle2",
        "late_angle2",
        "late_angle12",
        "late_mean",
        "late_std",
        "late_min",
        "late_rise",
    ]
    print("group,model,n," + ",".join(cols))
    for group, n in [("fit", 12), ("test", 7), ("extra", 10)]:
        for model in ["Full", "Back", "Med", "Brake"]:
            samples = [
                (q, rows[k, g, "Pt"])
                for (k, g, m), q in rows.items()
                if m == model and q["group"] == group
            ]
            assert len(samples) == n

            def error(c, x, y):
                e = float(x[c]) - float(y[c])
                return abs((e + 180) % 360 - 180 if "angle" in c else e)

            print(
                ",".join(
                    [group, model, str(n)]
                    + [f"{mean(error(c, x, y) for x, y in samples):.5f}" for c in cols]
                )
            )


if __name__ == "__main__":
    run()
