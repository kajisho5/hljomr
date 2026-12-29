"""Compare semitone steps separately from per-key accuracy."""

import csv
from math import isfinite
from pathlib import Path
from statistics import mean

root = Path(__file__).resolve().parent
notes = range(76, 92)
velocities = (38, 76, 115)
times = [f"t{t}" for t in range(200, 2101, 100)]


def load(names):
    rows = {}
    for name in names:
        with open(root / (name + ".csv")) as f:
            for r in csv.DictReader(f):
                k = (r.pop("model"), int(r.pop("key")), int(r.pop("v")))
                assert k not in rows
                rows[k] = {s: float(v) for s, v in r.items()}
                assert all(map(isfinite, rows[k].values())) and rows[k]["t100"] == 0
    return rows


def score(rows, m, k, v):
    actual = rows[m, k, v]
    target = rows["ref", k, v]

    def error(cols):
        return mean(abs(actual[c] - target[c]) for c in cols)

    return [
        actual["onset"],
        error(["tap"]),
        error(["edge"]),
        error(["high"]),
        error(["h2"]),
        error(["h3", "h4"]),
        error(times),
    ]


def step(rows, m, k, v, c):
    return rows[m, k + 1, v][c] - rows[m, k, v][c]


def write(name, header, items):
    with open(root / (name + ".csv"), "w") as f:
        out = csv.writer(f, lineterminator="\n")
        out.writerow(header.split())
        for row in items:
            out.writerow([round(x, 5) if isinstance(x, float) else x for x in row])


def main():
    models = ["1518", "cross", "ring", "body", "joint", "strong", "light", "1524"]
    rows = load(["base", *models[1:-1], "candidate"])
    expected = {
        (m, k, v)
        for m in ["ref", *models]
        for k in notes
        for v in (
            velocities if m in ("ref", "1518", "strong", "light", "1524") else (76,)
        )
    }
    assert rows.keys() == expected
    from plot import draw

    draw(rows)
    # The reported discontinuity is a change across two keys, not a
    # single-key score. Check each velocity separately and keep the rise.
    for v in velocities:
        ref, old, new = [step(rows, n, 79, v, "high") for n in ("ref", "1518", "1524")]
        assert new > 0 and abs(new - ref) < abs(old - ref)
    for k, metric in [(84, "tap"), (85, "h2")]:
        ref, old, new = [rows[n, k, 76][metric] for n in ("ref", "1518", "1524")]
        assert abs(new - ref) < abs(old - ref)
    summary = []
    changes = []
    for m in models:
        for v in velocities if m in ("1518", "strong", "light", "1524") else (76,):
            for k in range(76, 91):
                for c in ("high", "edge", "h2", "tap"):
                    a, b = [step(rows, n, k, v, c) for n in ("ref", m)]
                    changes.append([m, v, k, k + 1, c, a, b, abs(b - a)])
        for label, keys in [
            ("F#5-A5", range(78, 82)),
            ("C6-C#6", range(84, 86)),
            ("C6-G6", range(84, 92)),
            ("E5-G6", notes),
        ]:
            for v in (
                [76, 38, 115, 0] if m in ("1518", "strong", "light", "1524") else [76]
            ):
                pairs = [(k, u) for k in keys for u in ((v,) if v else velocities)]
                errors = [score(rows, m, k, u) for k, u in pairs]
                adjacent = mean(
                    abs(step(rows, m, k, u, "high") - step(rows, "ref", k, u, "high"))
                    for k, u in pairs
                    if k < keys[-1]
                )
                summary.append(
                    [
                        m,
                        label,
                        v or "all",
                        len(pairs),
                        *map(mean, zip(*errors, strict=True)),
                        adjacent,
                    ]
                )
    write(
        "summary",
        "model keys velocity count onset tap edge high h2 h3_4 decay high_step",
        summary,
    )
    write("steps", "model velocity lower upper metric ref actual abs_error", changes)


if __name__ == "__main__":
    main()
