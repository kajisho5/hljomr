"""Audit the attack comparison, with entire keys held back as a unit."""

import csv
from math import isfinite
from pathlib import Path
from statistics import mean

ROOT = Path(__file__).resolve().parent
MODELS = ("1400", "1500", "no64")
METRICS = ("attack", "upper", "tail")


def read(name):
    with (ROOT / name).open() as src:
        return list(csv.DictReader(src))


def pair(row):
    return int(row["key"]), int(row["v"])


def audit():
    keys = {
        pair(r)
        for r in read("../scale1500/keys.csv")
        if r["measured"] == "1" and int(r["key"]) >= 77
    }
    assert len(keys) == 95
    assert {k for k, v in keys} == set(range(77, 109))
    assert {k for k, v in keys if k % 4 == 0} == set(range(80, 109, 4))
    ref = {pair(r): r for r in read("../reduction/ref.csv") if r["side"] == "R"}
    rows = read("observations.csv")
    records = {(pair(r), r["model"]): r for r in rows}
    assert len(rows) == 285 and set(records) == {(k, m) for k in keys for m in MODELS}
    for m, d in [("1400", "material"), ("1500", "scale1500")]:
        previous = {
            pair(r): r for r in read("../" + d + "/all.csv") if r["side"] == "R"
        }
        for k in keys:
            for metric in METRICS:
                assert float(previous[k][metric]) == float(records[k, m][metric]), (
                    m,
                    k,
                    metric,
                )
    assert all(
        0 <= float(r["distance"]) <= 1 and all(isfinite(float(r[c])) for c in METRICS)
        for r in rows
    )
    assert all(0 <= float(records[k, "no64"]["delta64"]) <= 1 for k in keys)
    assert max(float(records[k, "no64"]["delta64"]) for k in keys) > 0
    with (ROOT / "summary.csv").open("w") as target:
        w = csv.writer(target, lineterminator="\n")
        w.writerow(
            [
                "subset",
                "velocity",
                "n",
                "model",
                "distance",
                "mae_attack",
                "mae_upper",
                "mae_tail",
                "delta64",
            ]
        )
        for group, pool in [
            ("all", keys),
            ("F5-G#6", {k for k in keys if k[0] < 93}),
            ("A6-C8", {k for k in keys if k[0] >= 93}),
            ("fit", {k for k in keys if k[0] % 4}),
            ("check", {k for k in keys if not k[0] % 4}),
        ]:
            for v in (0, 38, 76, 115):
                subset = sorted(k for k in pool if not v or k[1] == v)
                for m in MODELS:

                    def avg(field, m=m, subset=subset):
                        return round(
                            mean(float(records[k, m][field]) for k in subset), 7
                        )

                    mae = [
                        round(
                            mean(
                                abs(float(records[k, m][col]) - float(ref[k][col]))
                                for k in subset
                            ),
                            5,
                        )
                        for col in METRICS
                    ]
                    w.writerow(
                        [
                            group,
                            v,
                            len(subset),
                            m,
                            avg("distance"),
                            *mae,
                            avg("delta64") if m == "no64" else "",
                        ]
                    )


if __name__ == "__main__":
    audit()
