"""Offline, standard-library audit of the published measurements."""

from pathlib import Path
from collections import Counter
import csv, math, statistics


def table(stem):
    with (Path(__file__).parent / "tables" / (stem + ".csv")).open(
        encoding="utf-8"
    ) as f:
        return list(csv.DictReader(f))


def close(x, y):
    if not math.isclose(float(x), float(y), abs_tol=1e-8):
        raise ValueError((x, y))


def verify():
    runs = table("Runs")
    counts = Counter(r["run"] for r in table("Hits"))
    assert counts == {r["run"]: int(r["hits"]) for r in runs}
    assert len(runs) == 367 and sum(counts.values()) == 2551
    for file, control in [("Third", "Prev"), ("Second", "Solo")]:
        rows = table(file)
        for r in rows:
            ratio = 10 ** (float(r["incrementOver" + control]) / 10)
            cross = 1 + 2 * math.sqrt(ratio) * float(r["correlation"]) / (1 + ratio)
            close(r["cross_dB"], 10 * math.log10(cross))
            close(r["totalOver" + control], 10 * math.log10(cross * (1 + ratio)))
        print(file, len(rows))
    events = table("Gap-Events")
    for row in table("Gap"):
        matching = [
            q
            for q in events
            if all(row[i] == q[i] for i in ("key", "gap", "name"))
            and int(q["hit"]) >= 4
        ]
        assert len(matching) == 6
        close(row["rise"], statistics.median(float(q["rise"]) for q in matching))
    keys = table("Keys29")
    for name, expected in [("Body", 4.10), ("Motion", 3.84), ("Full", 3.80)]:
        ref = {r["key"]: r for r in keys if r["name"] == "Pt"}
        errors = [
            abs(float(r[h]) - float(ref[r["key"]][h]))
            for r in keys
            if r["name"] == name
            for h in ["H1", "H2", "H3", "H4"]
        ]
        assert len(errors) == 116
        close(round(statistics.mean(errors), 2), expected)
    for row in table("Third"):
        if row["key"] == "67" and row["gap"] == "233":
            print(row["name"], round(float(row["totalOverPrev"]), 2))
    print("OK")


if __name__ == "__main__":
    verify()
