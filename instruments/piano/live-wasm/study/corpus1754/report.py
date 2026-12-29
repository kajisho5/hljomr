"""Verify the nine-year audit from numeric summaries alone."""

import argparse
import csv
from collections import Counter
from math import isfinite
from pathlib import Path

from selection import flags

root = Path(__file__).resolve().parent
counts = {
    2004: 132,
    2008: 147,
    2009: 125,
    2011: 163,
    2013: 127,
    2014: 105,
    2015: 129,
    2017: 140,
    2018: 93,
}


def rows(path):
    with path.open() as f:
        yield from csv.DictReader(f)


def keyed(data):
    result = {}
    for r in data:
        assert all(isfinite(float(v)) for v in r.values())
        i = int(r["id"])
        assert i not in result
        result[i] = r
    return result


def collect(directory, mode):
    if mode == "full":
        years = {r["id"]: r["year"] for r in rows(root / "scan.csv")}
        data = keyed(
            {"year": years[r["id"]], **r}
            for name in ("full.csv", "selected.csv")
            for r in rows(directory / name)
        )
    else:
        data = keyed(
            {"year": y, **r}
            for y in counts
            for r in rows(
                root.parent / "maestro1751" / f"{mode}.csv"
                if y == 2013
                else directory / f"{mode}-{y}.csv"
            )
        )
    with (root / f"{mode}.csv").open("w") as f:
        writer = csv.DictWriter(
            f, fieldnames=next(iter(data.values())).keys(), lineterminator="\n"
        )
        writer.writeheader()
        writer.writerows(data[i] for i in sorted(data))


def signal(r):
    assert 0 < float(r["rms"]) <= float(r["peak"])
    assert 0 <= int(r["peak_frame"]) < int(r["frames"])
    assert 0 <= float(r["end_rms"]) <= float(r["peak"])
    assert 0 < float(r["max_step"]) <= 2 * float(r["peak"]) + 1e-7
    assert int(r["hits"]) > 0 and int(r["lost"]) == 0


def report():
    a, b = (keyed(rows(root / f"{mode}.csv")) for mode in ("scan", "focus"))
    assert a.keys() == b.keys()
    assert Counter(int(r["year"]) for r in a.values()) == counts
    reasons = {}
    for i, r in a.items():
        q = b[i]
        signal(q)
        assert r["year"] == q["year"]
        assert 0 <= int(q["start"]) < int(r["frames"])
        assert int(q["start"]) + int(q["frames"]) <= int(r["frames"]) + 1200
        assert 0 < int(q["hits"]) <= int(r["hits"])
        assert 1 <= int(r["min"]) <= int(r["max"]) <= 127
        assert int(q["old_lost"]) == int(q["early"])
        assert not int(r["short"]) or int(q["early"]) > 0
        reasons[i] = ["2013"] if int(r["year"]) == 2013 else flags(r, q)
    pairs = list(rows(root / "collisions.csv"))
    assert Counter(int(r["id"]) for r in pairs) == Counter(
        {i: int(r["fast"]) for i, r in a.items() if int(r["fast"])}
    )
    assert len({(r["id"], r["pair"]) for r in pairs}) == len(pairs)
    for r in pairs:
        assert 0 < int(r["gap_frames"]) <= 576
        assert r["stronger"] in ("first", "second")
        assert 0 < float(r["prior_rms"]) < float(r["new_rms"]) <= float(r["new_peak"])
    wanted = {i for i, v in reasons.items() if v}
    assert len(wanted) == 170
    lines = [
        "# MAESTRO 9年分の検査結果",
        "",
        "[測定方法](README.md) ｜ [全打鍵の集計](scan.csv) ｜ [重点区間](focus.csv) ｜ [同じ鍵の再打鍵](collisions.csv)",
        "",
        "|年|演奏|打鍵|12 ms未満|抜粋の打鍵|取り消し（旧）|取り消し（新）|通し対象|",
        "|---|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for year in [*counts, "合計"]:
        ids = [i for i, r in a.items() if year == "合計" or int(r["year"]) == year]
        values = [
            len(ids),
            *(
                sum(int(t[i][k]) for i in ids)
                for t, k in (
                    (a, "hits"),
                    (a, "short"),
                    (b, "hits"),
                    (b, "old_lost"),
                    (b, "lost"),
                )
            ),
            len(wanted.intersection(ids)),
        ]
        lines.append(f"|{year}|" + "".join(f"{n:,}|" for n in values))
    if (root / "full.csv").exists():
        full = keyed(rows(root / "full.csv"))
        assert full.keys() == wanted
        for i, r in full.items():
            signal(r)
            assert all(r[k] == a[i][k] for k in ("year", "frames", "hits"))
            assert r["early"] == a[i]["short"]
        hours = sum(int(r["frames"]) for r in full.values()) / 172800000
        lines.extend(
            [
                "",
                "## 終端までの演算",
                "",
                "[計測値](full.csv)",
                "",
                f"余韻込みで{hours:.3f}時間。番号はMAESTROのJSONに対応。",
                "",
                "|番号|年|理由|打鍵|早期離鍵|取り消し|ピーク|末尾100 msの実効値|",
                "|---:|---:|---|---:|---:|---:|---:|---:|",
            ]
        )
        for i, r in sorted(full.items()):
            lines.append(
                "|"
                + "|".join(
                    [
                        str(i),
                        r["year"],
                        ", ".join(reasons[i]),
                        r["hits"],
                        r["early"],
                        r["lost"],
                        r["peak"],
                        r["end_rms"],
                    ]
                )
                + "|"
            )
    (root / "results.md").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--collect", type=Path)
    ap.add_argument("--full", action="store_true")
    args = ap.parse_args()
    if args.collect:
        for mode in ["full"] if args.full else ["scan", "focus"]:
            collect(args.collect, mode)
    report()
