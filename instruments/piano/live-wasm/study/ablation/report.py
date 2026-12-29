"""Recalculate changes using only the published features."""

import csv
from math import isfinite
from pathlib import Path
from statistics import mean

root = Path(__file__).resolve().parent


def read(name):
    with (root / name).open() as stream:
        return list(csv.DictReader(stream))


def main():
    levels = {
        (r["key"], r["v"]): r
        for r in read("../material/keys.csv")
        if r["use"] == "measured"
    }
    rows = read("observations.csv") + read("candidate.csv")
    trials = {(r["id"], r["key"], r["v"]): r for r in rows}
    expected = {("ref", key, v) for key in ("28", "86") for v in ("38", "76", "115")}
    for i in range(1401, 1411):
        keys = ["28", "86"] if i == 1401 else ["86"] if i <= 1406 else ["28"]
        expected.update((str(i), key, v) for key in keys for v in ("38", "76", "115"))
    assert set(trials) == expected and len(trials) == len(rows)
    summary = []
    for (i, k, v), r in sorted(trials.items()):
        if i == "ref":
            continue
        cols = ["window" + str(j) for j in range(1, 10 if k == "28" else 12)]
        ref = trials["ref", k, v]
        error = mean(abs(float(r[c]) - float(ref[c])) for c in cols)
        level = levels[k, v]
        if i == "1401":
            for c in ["upper", "tail"]:
                assert abs(float(level["1400_" + c]) - float(r[c])) < 0.002
        if i == "1410":
            target = trials["1409" if v == "38" else "1408", k, v]
            assert all(r[c] == target[c] for c in [*cols, "upper", "tail"])
        values = [error] + [
            abs(float(level["recorded_" + c]) - float(r[c]))
            for c in ["tail", "upper", "attack"]
        ]
        assert all(map(isfinite, values))
        summary.append([i, k, v, len(cols), *[round(x, 4) for x in values]])
    release = read("release.csv")
    assert len(release) == 10
    for row in release:
        assert (float(row["residual_db"]) > -240) == ("28" in row["keys"].split("+"))
    perf = read("perform.csv")
    assert len(perf) == 25 and all(
        r["exact"] == r["panic_zero"] == "true" for r in perf
    )
    with (root / "summary.csv").open("w") as stream:
        w = csv.writer(stream, lineterminator="\n")
        w.writerow(
            [
                "id",
                "key",
                "v",
                "windows",
                "curve_mae_db",
                "tail_error_db",
                "upper_error_db",
                "attack_error_db",
            ]
        )
        w.writerows(summary)
    with (root / "index.csv").open("w") as stream:
        w = csv.writer(stream, lineterminator="\n")
        w.writerow(["id", "file", "rows"])
        for i in range(1401, 1411):
            w.writerow(
                [
                    i,
                    "candidate.csv" if i == 1410 else "observations.csv",
                    sum(r["id"] == str(i) for r in rows),
                ]
            )


if __name__ == "__main__":
    main()
