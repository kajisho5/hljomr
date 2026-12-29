"""Rebuild the 88-key report from stored numeric measurements only."""

import csv
from math import isfinite
from pathlib import Path
from statistics import mean, median

root = Path(__file__).resolve().parent
velocities = (38, 76, 115)
notes = range(21, 109)
keys = [(k, v) for k in notes for v in velocities]
groups = ((21, 108), (21, 35), (36, 52), (53, 76), (77, 108), (77, 92), (93, 108))
metrics = ("rms", "upper", "tail", "attack", "body", "late")
models = ("1400", "trial", "1500")


def read(name):
    with (root / name).open() as stream:
        return list(csv.DictReader(stream))


def write(name, cols, rows):
    with (root / name).open("w") as dst:
        w = csv.writer(dst, lineterminator="\n")
        w.writerow(cols)
        w.writerows(rows)


def pair(r):
    return int(r["key"]), int(r["v"])


def capture(path):
    rows = read(path)
    if path != "../reduction/ref.csv":
        assert len(rows) == 528
        assert {(*pair(r), r["side"]) for r in rows} == {
            (*p, s) for p in keys for s in "LR"
        }
        assert all(isfinite(float(r[m])) for r in rows for m in metrics)
        if not path.startswith("../"):
            assert all(int(r["id"]) == 1390 + int(r["key"]) for r in rows)
    return {
        pair(r): r for r in rows if r["side"] == ("L" if int(r["key"]) < 60 else "R")
    }


def assess():
    valid = {pair(r) for r in read("../material/keys.csv") if r["use"] == "measured"}
    assert len(valid) == 255
    ref = capture("../reduction/ref.csv")
    takes = [capture(p) for p in ["../material/all.csv", "trial.csv", "all.csv"]]
    assert valid <= ref.keys()
    offsets = [
        {
            v: median(
                float(d[p]["rms"]) - float(ref[p]["rms"]) for p in valid if p[1] == v
            )
            for v in velocities
        }
        for d in takes
    ]
    write(
        "offsets.csv",
        ["model", "v", "median_db"],
        [
            [m, v, round(off[v], 5)]
            for m, off in zip(models, offsets)
            for v in velocities
        ],
    )

    def delta(p, metric):
        return [
            float(d[p][metric])
            - float(ref[p][metric])
            - (o[p[1]] if metric == "rms" else 0.0)
            for d, o in zip(takes, offsets)
        ]

    out = []
    for k, v in keys:
        p = k, v
        errs = (
            [round(t, 4) for c in metrics for t in delta(p, c)]
            if p in valid
            else [""] * len(metrics) * 3
        )
        out.append([1390 + k, k, v, int(p in valid), *errs])
    write(
        "keys.csv",
        ["id", "key", "v", "measured", *[m + "_" + c for c in metrics for m in models]],
        out,
    )
    summary = []
    for low, high in groups:
        for vel in (0, *velocities):
            subset = [
                p
                for p in keys
                if p in valid and low <= p[0] <= high and vel in (0, p[1])
            ]
            for metric in metrics:
                errors = [[abs(round(y, 4)) for y in delta(p, metric)] for p in subset]
                a, b, c = zip(*errors)
                better = sum(z < x for x, z in zip(a, c))
                worse = sum(z > x for x, z in zip(a, c))
                summary.append(
                    [
                        low,
                        high,
                        vel,
                        metric,
                        len(errors),
                        *[round(mean(col), 4) for col in [a, b, c]],
                        better,
                        worse,
                        len(errors) - better - worse,
                    ]
                )
    write(
        "summary.csv",
        [
            "lo",
            "hi",
            "v",
            "metric",
            "n",
            "mae1400",
            "trial",
            "mae1500",
            "improved",
            "worse",
            "equal",
        ],
        summary,
    )
    # Check the change across neighbouring keys on the same microphone.
    steps = []
    for v in velocities:
        for k in range(22, 109):
            if k == 60:
                continue
            step = [
                round(float(d[k, v]["rms"]) - float(d[k - 1, v]["rms"]), 4)
                for d in takes
            ]
            steps.append([k - 1, k, v, *step])
    write("steps.csv", ["from", "to", "v", *models], steps)
    floors = {pair(r): r for r in read("../soft/floor.csv")}
    clean = []
    for metric, field in (("upper", "u20"), ("tail", "f880")):
        for vel in (0, *velocities):
            selection = [
                p
                for p in keys
                if p in valid
                and p[0] >= 77
                and vel in (0, p[1])
                and floors[p][field]
                and float(floors[p][field]) >= 10
            ]
            means = [
                round(mean(abs(delta(p, metric)[i]) for p in selection), 4)
                if selection
                else ""
                for i in range(3)
            ]
            clean.append([metric, field, vel, len(selection), *means])
    write(
        "floor.csv", ["metric", "proxy", "v", "n", "mae1400", "trial", "mae1500"], clean
    )
    return summary


def index():
    assert all(r["exact1500"] == r["exact1400"] == "true" for r in read("clock.csv"))
    assert len(read("clock.csv")) == 6
    perf = read("perform.csv")
    assert len(perf) == 25 and all(
        r["exact"] == r["panic_zero"] == "true" for r in perf
    )
    times = read("timing.csv")
    assert len(times) == 20 and all(int(r["min_frames"]) > 0 for r in times)
    for j in range(1, 11):
        assert {r["variant"] for r in times if int(r["round"]) == j} == {
            "original",
            "candidate",
        }
    room = read("room.csv")
    assert {(r["notes"], int(r["v"])) for r in room} == {
        ("96+100+103", 76),
        ("21", 115),
        ("28", 115),
        ("96", 38),
        ("108", 38),
    }
    assert all(r["takes"] == "2" and r["different"] == "true" for r in room)
    neighbors = read("neighbors.csv")
    assert {(int(r["model"]), int(r["v"])) for r in neighbors} == {
        (m, v) for m in (1400, 1410, 1500) for v in velocities
    }
    assert all(
        abs(
            float(r["gap_db"])
            - float(r["E1"])
            + (float(r["Dsharp1"]) + float(r["F1"])) / 2
        )
        < 0.001
        for r in neighbors
    )
    rows = [[1390 + k, "all.csv", k, 6] for k in notes]
    rows += [
        [1499, "timing.csv", "pairs", len(times)],
        [1500, "room.csv", "all", len(room)],
    ]
    assert [r[0] for r in rows] == list(range(1411, 1501))
    write("index.csv", ["id", "file", "selector", "rows"], rows)


if __name__ == "__main__":
    assess()
    index()
