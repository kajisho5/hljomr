"""Regenerate the comparisons from stored numbers with Python 3.10+."""

import csv
import itertools
from math import atan2, ceil, degrees, isclose, isfinite, log10
from pathlib import Path
from statistics import median

root = Path(__file__).resolve().parent
sizes = (24, 36, 48, 60, 72, 84)
bands = (0, 500, 1000, 2000, 5000, 10000)
reductions = ("first64", "below10k", "grouped", "guard")


def read(name):
    with (root / name).open() as f:
        return list(csv.DictReader(f))


def write(name, header, rows):
    with (root / name).open("w") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(header.split())
        w.writerows(rows)


def phase(r, prefix=""):
    return degrees(atan2(r[prefix + "im"], r[prefix + "re"]))


def errors(rows, ref):
    db = sorted(
        abs(10 * log10(a["re"] / b["re"])) for a, b in zip(rows, ref, strict=True)
    )
    angles = [abs(phase(a) - phase(b)) for a, b in zip(rows, ref, strict=True)]
    return [
        len(db),
        *[
            round(v, 6)
            for v in (median(db), db[ceil(0.9 * len(db)) - 1], max(db), max(angles))
        ],
    ]


def audit():
    density = {r["case"]: int(r["below_10000"]) for r in read("density.csv")}
    assert set(density) == {
        "iso-48",
        "ribs-48",
        "bare-48",
        *(f"full-{i}" for i in sizes),
    }
    loads = {}
    for raw in read("loads.csv"):
        name = raw.pop("case")
        r = {k: float(v) for k, v in raw.items()}
        assert all(isfinite(v) for v in r.values())
        a, b, c = r["re"], r["next_re"], r["cross_re"]
        assert min(a, b) > 0 and c * c <= a * b * (1 + 1e-8)
        for value, sign in [("even", 1), ("odd", -1)]:
            assert r[value] >= 0 and isclose(
                r[value], (a + b) / 2 + sign * c, rel_tol=1e-6, abs_tol=1e-10
            )
        for key, count in [("power_one", 1), ("power_together", r["strings"])]:
            z = r["z"] * count
            reflected = ((1 - z * a) ** 2 + (z * r["im"]) ** 2) / (
                (1 + z * a) ** 2 + (z * r["im"]) ** 2
            )
            assert 0 <= r[key] <= 1 and isclose(
                1 - reflected, r[key], rel_tol=1.0e-6, abs_tol=1.0e-13
            )
        loads.setdefault(name, []).append(r)
    assert set(loads) == set(density) | set(reductions)
    ref = loads["full-84"]
    for values in loads.values():
        assert [(r["key"], r["partial"]) for r in values] == [
            (k, n) for k in range(21, 109) for n in (1, 2)
        ]
        assert [r["hz"] for r in values] == [r["hz"] for r in ref]
    tests = [(f"full-{j}", f"full-{i}") for i, j in itertools.pairwise(sizes)]
    tests.extend((m, "full-84") for m in reductions)
    out = []
    for candidate, baseline in tests:
        for lo, hi in [(0, 10000), *itertools.pairwise(bands)]:
            data = [
                [r for r in loads[label] if lo <= r["hz"] < hi]
                for label in (candidate, baseline)
            ]
            out.append([candidate, baseline, lo, hi, *errors(*data)])
    write(
        "convergence.csv",
        "candidate baseline from_hz to_hz n median_db p90_db max_db max_phase_deg",
        out,
    )
    assert abs(density["full-84"] / density["full-72"] - 1) < 0.02
    assert max(x[6] for x in out if x[0] == "full-84") < 1
    sweep = [{k: float(v) for k, v in x.items()} for x in read("sweep.csv")]
    assert len(sweep) == 2049 and sweep[0]["hz"] == 20 and sweep[-1]["hz"] == 10000
    assert all(x["hz"] < y["hz"] for x, y in itertools.pairwise(sweep))
    assert all(all(isfinite(y) for y in x.values()) for x in sweep)
    summary = []
    for name in ("cut", "grouped", "guard"):
        data = [{"re": x[name + "_re"], "im": x[name + "_im"]} for x in sweep]
        assert min(x["re"] for x in data) > 0
        worst = max(sweep, key=lambda x: abs(phase(x) - phase(x, name + "_")))
        summary.append([name, *errors(data, sweep), worst["hz"]])
    assert summary[-1][-2] < 1 and summary[-1][-3] < 0.01
    write(
        "sweep_errors.csv",
        "case n median_db p90_db max_db max_phase_deg worst_phase_hz",
        summary,
    )
    return sweep


if __name__ == "__main__":
    audit()
