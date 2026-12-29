"""Check the per-performance measurements. Needs no sound files or scores."""

import csv
from math import isfinite
from pathlib import Path

here = Path(__file__).resolve().parent


def read(file):
    data = {}
    with (here / file).open() as f:
        for row in csv.DictReader(f):
            n = int(row.pop("id"))
            assert n not in data and all(isfinite(float(x)) for x in row.values())
            data[n] = {k: float(x) for k, x in row.items()}
    return data


scan = read("scan.csv")
focus = read("focus.csv")
assert scan.keys() == focus.keys() and len(scan) == 127
assert sum(r["hits"] for r in scan.values()) == 546061
assert sum(r["short"] for r in scan.values()) == 4946
assert sum(r["short"] > 0 for r in scan.values()) == 111
assert all(r["overlap"] == r["fast"] == r["orphan"] == 0 for r in scan.values())
assert all(
    r["velocities"] > 1 and 0 < r["min"] < r["max"] <= 127 for r in scan.values()
)
for i, r in focus.items():
    assert r["lost"] == 0 and r["old_lost"] == r["early"]
    assert (r["early"] > 0) == (scan[i]["short"] > 0)
    assert r["peak"] >= r["rms"] > 0 and r["hits"] > 0
    assert r["start"] + r["frames"] <= scan[i]["frames"] + 1200
    if not r["early"]:
        assert r["peak"] == r["old_peak"] and r["rms"] == r["old_rms"]

lines = [
    "# MAESTRO 2013　演奏ごとの検査結果",
    "",
    "[測定条件](README.md) ｜ [全イベントの集計](scan.csv) ｜ [短区間の新旧比較](focus.csv)",
    "",
    "番号はMAESTRO v3のメタデータの行番号。長さには試奏室の終端処理2.5秒を含む。短音は12 ms未満で離鍵した打鍵。右の2列は各曲の抜粋で、打弦前に取り消された件数。",
    "",
    "|番号|秒|打鍵|短音|250 ms以内の同音反復|最大打鍵数/秒|旧・抜粋|修正後・抜粋|",
    "|---:|---:|---:|---:|---:|---:|---:|---:|",
]
for i, r in sorted(scan.items(), key=lambda p: -p[1]["short"]):
    s = focus[i]
    lines.append(
        f"|{i}|{r['frames'] / 48000:.2f}|{r['hits']:.0f}|{r['short']:.0f}|{r['repeats']:.0f}|{r['peak_second']:.0f}|{s['old_lost']:.0f}|{s['lost']:.0f}|"
    )
(here / "results.md").write_text("\n".join(lines) + "\n")
print(
    "excerpts",
    len(focus),
    "hits",
    sum(r["hits"] for r in focus.values()),
    "old losses",
    sum(r["old_lost"] for r in focus.values()),
)
