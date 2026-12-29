"""Compare every strike to the same reference windows as 1504–1505."""

import csv
import sys
from math import isfinite
from pathlib import Path
from statistics import mean

root = Path(__file__).resolve().parent
sys.path.insert(0, str(root.parent / "c5"))
from plot_c5 import draw
from report import keys, metrics, pair, read, times, valley, velocities


def run(files):
    target = {pair(r): r for r in read("../reduction/ref.csv") if r["side"] == "R"}
    ref = {pair(r): r for r in read("envelopes.csv") if r["model"] == "ref"}
    old = {pair(r): r for r in read("errors.csv") if r["model"] == "1500"}

    def curve(r):
        return [float(r[f"t{t}"]) for t in times]

    results = {}
    for file in files:
        rows = read("../c5_voice/" + file + ".csv")
        for r in rows:
            p = pair(r)
            y = curve(r)
            z = curve(ref[p])
            gate = float(ref[p]["floor"]) + 10
            err = [abs(a - b) for a, b in zip(y[1:], z[1:], strict=True) if b >= gate]
            cols = ["distance", *metrics, "h2", "h3"]
            fields = [
                float(r["distance"]),
                *[round(float(r[c]) - float(target[p][c]), 4) for c in metrics],
                float(r["h2"]),
                float(r["h3"]),
            ]
            assert all(map(isfinite, y + fields)) and y[0] == 0 and err
            if r["model"] == "1500":
                assert all(
                    abs(a - float(old[p][c])) < 1e-5
                    for c, a in zip(cols, fields, strict=True)
                )
            group = results.setdefault(r["model"], {})
            assert p not in group
            group[p] = [*fields, round(mean(err), 5), *valley(y)]
    # Pilot and release use different entry points to reach the same bridge.
    for p, row in results["bridge"].items():
        assert row == results["1512"][p]
    summaries = []
    details = []
    for model, data in results.items():
        notes = keys if model in ("1500", "1509", "1512") else (71, 72, 73)
        assert set(data) == {(k, v) for k in notes for v in velocities}
        details.extend([model, k, v, *a] for (k, v), a in data.items())

        def stats(keys, data=data):
            values = [r[:9] for (k, v), r in data.items() if k in keys]
            return [round(mean(map(abs, c)), 5) for c in zip(*values, strict=True)]

        for label, noteset in [
            ("focus", (71, 72, 73)),
            *((str(k), [k]) for k in notes),
        ]:
            summaries.append([model, label, *stats(noteset)])
        if notes == keys:
            summaries.append([model, "outside", *stats([69, 70, 74, 75])])
    columns = [*cols, "fundamental_mae"]
    save("summary", ["model", "group", *columns], summaries)
    save(
        "errors",
        ["model", "key", "v", *columns, "dip_ms", "dip_db", "recovery_db"],
        details,
    )


def save(name, cols, rows):
    with (root / (name + ".csv")).open("w") as stream:
        out = csv.writer(stream, lineterminator="\n")
        out.writerow(cols)
        out.writerows(rows)


def spectrum():
    rows = read("../c5_voice/partials.csv")
    data = {(r["model"], *pair(r), int(r["start_ms"])): r for r in rows}
    models = ["1500", "1509", "fixed", "1512", "variable"]
    assert len(rows) == len(data) == 108
    columns = [f"h{i}" for i in range(2, 11)] + ["residual"]
    table = []
    for model in models:
        for start in (0, 20):
            errors = []
            for key in (71, 72, 73):
                for v in velocities:
                    a, b = [data[m, key, v, start] for m in (model, "ref")]
                    errors.append([abs(float(a[c]) - float(b[c])) for c in columns])
            avg = [mean(c) for c in zip(*errors, strict=True)]
            assert all(map(isfinite, avg))
            table.append(
                [model, start, *[round(a, 4) for a in avg], round(mean(avg[3:6]), 4)]
            )
    save("spectrum", ["model", "start_ms", *columns, "h5_to_h7"], table)


if __name__ == "__main__":
    manifest = read("../c5_voice/index.csv")
    assert [int(r["id"]) for r in manifest] == list(range(1506, 1513))
    for row in manifest:
        assert len(read("../c5_voice/" + row["file"])) == int(row["rows"])
    run(["final", "impact", "rotation", "pickup", "response", "candidate"])
    spectrum()
    draw()
