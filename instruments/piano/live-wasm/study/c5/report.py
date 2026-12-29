"""EXP1504–1505. Signed errors, aggregate absolute errors and fundamental valleys."""

import csv
from math import isfinite
from pathlib import Path
from statistics import mean

root = Path(__file__).resolve().parent
models = ("1400", "1500", "noMiddle", "noThirdTrim", "noSecondTrim", "noQuiet")
probes = ("ref", "1400", "1500", "half", "double", "noThird", "triple")
keys = range(69, 76)
velocities = (38, 76, 115)
times = list(range(100, 2101, 25))
metrics = ["upper", "attack", "body", "late", "tail"]
harmonics = ["h2", "h3", "f440", "h2_440", "h3_440", "f880", "h2_880", "h3_880"]


def read(file):
    with (root / file).open() as f:
        return list(csv.DictReader(f))


def write(file, header, rows):
    with (root / file).open("w") as f:
        out = csv.writer(f, lineterminator="\n")
        out.writerow(header)
        out.writerows(rows)


def pair(r):
    return int(r["key"]), int(r["v"])


def check(rows, labels):
    expected = {(m, k, v) for m in labels for k in keys for v in velocities}
    assert (
        len(rows) == len(expected)
        and {(r["model"], *pair(r)) for r in rows} == expected
    )


def spectrum():
    rows = read("observations.csv")
    check(rows, models)
    ref = {(pair(r)): r for r in read("../reduction/ref.csv") if r["side"] == "R"}
    controls = {
        m: {pair(r): r for r in read("../" + d + "/all.csv") if r["side"] == "R"}
        for m, d in [("1400", "material"), ("1500", "scale1500")]
    }
    out = []
    for r in rows:
        model = r["model"]
        p = pair(r)
        if model in controls:
            assert all(float(controls[model][p][c]) == float(r[c]) for c in metrics)
        a = [
            float(r["distance"]),
            *[round(float(r[c]) - float(ref[p][c]), 4) for c in metrics],
            *[float(r[c]) for c in harmonics],
        ]
        assert all(map(isfinite, a)) and 0 <= a[0] <= 1
        out.append([model, *p, *a])
    cols = ["distance", *metrics, *harmonics]
    write("errors.csv", ["model", "key", "v", *cols], out)
    agg = []
    for m in models:
        for key in [0, 71, 72, 73]:
            data = [r[3:] for r in out if r[0] == m and key in (0, r[1])]
            agg.append(
                [
                    m,
                    key,
                    len(data),
                    *[round(mean(map(abs, c)), 5) for c in zip(*data, strict=True)],
                ]
            )
    write("summary.csv", ["model", "key", "n", *cols], agg)


def valley(y):
    # First clear minimum in the first 1.6 s. Both shoulders must be
    # at least 3 dB above it within 400 ms. A monotone fade has none.
    for i, t in enumerate(times):
        if 150 <= t <= 1600 and y[i - 1] > y[i] <= y[i + 1]:
            left = max(y[max(0, i - 16) : i])
            right = max(y[i + 1 : i + 17])
            if min(left, right) - y[i] >= 3:
                return [t, y[i], round(right - y[i], 4)]
    return ["", "", ""]


def compare():
    rows = read("envelopes.csv")
    check(rows, probes)
    curves = {(r["model"], *pair(r)): [float(r[f"t{t}"]) for t in times] for r in rows}
    bg = {
        pair(r): float(r["floor"]) if r["floor"] else None
        for r in rows
        if r["model"] == "ref"
    }
    out = []
    sums = {m: [] for m in probes}
    for (m, k, v), y in curves.items():
        assert all(map(isfinite, y)) and y[0] == 0.0
        reference = curves["ref", k, v]
        floor = bg[k, v]
        diff = [
            abs(a - b)
            for a, b in zip(y[1:], reference[1:], strict=True)
            if floor is not None and b >= floor + 10
        ]
        error = mean(diff) if diff else None
        if error is not None:
            sums[m].append(error)
        out.append(
            [
                m,
                k,
                v,
                *valley(y),
                len(diff),
                round(error, 5) if error is not None else "",
            ]
        )
    write(
        "valleys.csv",
        [
            "model",
            "key",
            "v",
            "first_ms",
            "relative_db",
            "recovery_db",
            "valid_windows",
            "mae_db",
        ],
        out,
    )
    write(
        "decay.csv",
        ["model", "n", "mean_mae_db"],
        [[m, len(a), round(mean(a), 5)] for m, a in sums.items() if m != "ref"],
    )
    return curves


if __name__ == "__main__":
    spectrum()
    compare()
