"""Check archived tables and print comparable group means."""

import csv
import math
import sys
from pathlib import Path
from statistics import mean, pstdev

from release_cases import label


def read(root, n):
    with (root / (n + ".csv")).open(encoding="utf-8-sig") as f:
        return list(csv.DictReader(f))


def cond(r):
    return tuple(int(r[k]) for k in ["key", "gap", "firstGate", "gate", "pedal"]) + (
        int(r.get("velocity", 76)),
    )


def check(r):
    amp = 10 ** ((float(r["r"]) - float(r["y"])) / 20)
    ratio = 1 + amp**2 + 2 * amp * float(r["cor"])
    assert abs(10 * math.log10(ratio) - float(r["delta"])) < 1e-8
    assert abs(10 * math.log10(ratio / (1 + amp**2)) - float(r["cross"])) < 1e-8
    if "preMax" in r:
        assert float(r["preMax"]) < 1e-6


def results(rows, pt, group):
    for m in dict.fromkeys(r["model"] for r in rows):
        part = [r for r in rows if r["model"] == m]
        assert len({cond(r) for r in part}) == len(part)

        def err(key, part=part):
            return mean(abs(float(r[key]) - float(pt[cond(r)][key])) for r in part)

        def avg(key, part=part):
            return mean(float(r[key]) for r in part)

        yield {
            "group": group,
            "model": m,
            "n": len(part),
            "deltaMAE": err("delta"),
            "crossMAE": err("cross"),
            "tailMAE": err("y"),
            "incrementMAE": err("r"),
            "stdMean": avg("lateStd"),
            "stdMAE": err("lateStd"),
            "simMean": avg("similarity"),
            "simMAE": err("similarity"),
        }


def timbre(rows):
    for m in dict.fromkeys(r["model"] for r in rows):
        part = [r for r in rows if r["model"] == m]
        out = {"model": m}
        for key in ("level", "H1", "H2", "H3", "upper", "centroid"):
            items = {}
            for q in part:
                if int(q["hit"]) > 3:
                    items.setdefault((q["key"], q["gap"]), []).append(float(q[key]))
            assert len(items) == 6 and all(len(x) == 6 for x in items.values())
            out[key + "Mean"] = mean(mean(x) for x in items.values())
            out[key + "SD"] = mean(pstdev(x) for x in items.values())
        yield out


def verify(root):
    expected = {
        "full": 44,
        "pt": 44,
        "pad": 44,
        "stable": 44,
        "challenge": 48,
        "ptcheck": 16,
        "late": 32,
        "rebound": 30,
        "bracket": 24,
        "pilot": 48,
        "med": 28,
        "elastic": 70,
        "lift": 16,
        "pedals": 16,
        "priorpt": 23,
        "prior": 46,
        "rate": 30,
        "timbre": 270,
    }
    t = {k: read(root, k) for k in expected}
    for k, n in expected.items():
        assert len(t[k]) == n, (k, len(t[k]))
    t["qc"] = read(root, "qc")
    for n in set(t) - {"qc", "timbre"}:
        for r in t[n]:
            check(r)
    pt = {cond(r): r for n in ["pt", "ptcheck"] for r in t[n]}
    assert len(pt) == 60
    paired = [r for r in t["qc"] if r["source"] == "initial"]
    assert len(paired) == 60
    by_tag = {
        label(*cond(q)[: (6 if "velocity" in q else 5)], 9): q for q in pt.values()
    }
    assert len(by_tag) == 60
    for q in paired:
        accepted = next(
            r
            for r in t["qc"]
            if r["condition"] == q["condition"] and float(r["preMax"]) < 1e-6
        )
        assert (
            abs(float(by_tag[q["condition"]]["delta"]) - float(accepted["delta"]))
            < 1e-9
        )
    base = t["pt"] + t["full"] + t["pad"] + t["stable"]
    basic = (
        [r for r in base if cond(r)[2:5] == (120, 120, 127)]
        + t["bracket"]
        + t["rebound"]
    )
    subset = [r for r in base if r["pedal"] != "127"] + t["pedals"] + t["lift"]
    more = t["ptcheck"] + t["challenge"] + t["late"]
    comparison = {(q["key"], q["gap"], q["model"]): q for q in basic}
    for q in t["rate"]:
        if q["rate"] == "48000":
            a = comparison[q["key"], q["gap"], q["model"]]
            assert abs(float(q["delta"]) - float(a["delta"])) < 1e-6
            if q["model"] == "Full":
                assert float(q["gateError"]) == 0
    for q in t["timbre"]:
        if q["model"] in ("Full", "Pad", "Steady") and q["hit"] == "3":
            a = comparison[q["key"], q["gap"], q["model"]]
            assert abs(float(a["mJ3"]) - float(q["work"])) < 1e-7
    yield from results(basic, pt, "six")
    yield from results(subset, pt, "damping")
    yield from results(more, pt, "challenge")
    previous = {cond(q): q for q in t["priorpt"]}
    assert len(previous) == 23 and not (set(pt) & set(previous))
    yield from results(t["priorpt"] + t["prior"], previous, "prior")


def save(rows):
    data = list(rows)
    w = csv.DictWriter(sys.stdout, fieldnames=list(data[0]), lineterminator="\n")
    w.writeheader()
    for r in data:
        w.writerow(
            {k: round(v, 7) if isinstance(v, float) else v for k, v in r.items()}
        )


if __name__ == "__main__":
    root = (
        Path(sys.argv[1])
        if len(sys.argv) > 1 and sys.argv[1] != "--timbre"
        else Path(__file__).parent / "release_tables"
    )
    if "--timbre" in sys.argv:
        save(timbre(read(root, "timbre")))
    else:
        save(verify(root))
