"""Recompute paired errors from public tables alone. No reference plug-in needed."""

import csv
import math
import statistics as st
import sys
from pathlib import Path

here = Path(__file__).resolve().parent


def read(path):
    with path.open(encoding="utf-8-sig") as f:
        for row in csv.DictReader(f):
            out = {}
            for k, v in row.items():
                if k not in ("model", "stage", "source", "pose", "split") and v:
                    v = float(v)
                    assert math.isfinite(v), (path, row)
                out[k] = v
            yield out


def output(path, rows, write):
    if write:
        with path.open("x", newline="") as f:
            w = csv.DictWriter(f, fieldnames=rows[0])
            w.writeheader()
            w.writerows(rows)
    else:
        expected = list(read(path))
        assert len(rows) == len(expected)
        for a, b in zip(rows, expected):
            for k, x in a.items():
                assert x == b[k] or (
                    isinstance(x, (int, float)) and abs(x - b[k]) < 1e-8
                ), (path, k, x, b[k])
    print(path.name, len(rows))


def verify(p, write):
    def table(name):
        return list(read(p / (name + ".csv")))

    fits = {55, 60, 64, 67, 68, 69, 70, 72}
    groups = [("fit", fits), ("other", {57, 62, 65, 66, 71, 74, 76})]
    models = {}
    for name, num in [
        ("base", 45),
        ("confirm", 135),
        ("hybrid", 135),
        ("spread", 270),
        ("layer", 180),
        ("pt", 45),
    ]:
        data = table(name)
        if name != "pt":
            hits = table(name + "-hits")
            assert len(hits) == num and min(r["work_mJ"] for r in hits) > 0
        for r in data:
            if r["stage"] == "total":
                idx = r["key"], r["velocity"], r["start"]
                m = models.setdefault(r["model"], {})
                assert idx not in m
                m[idx] = r
    pt = models.pop("Pt")
    base = models["Full"]
    assert len(pt) == 270 and pt.keys() == base.keys()
    initial = fits | groups[1][1]
    fresh = set(range(48, 77)) - initial
    groups.extend([("initial", initial), ("fresh", fresh), ("all", initial | fresh)])
    assert len(table("fresh-hits")) == 126
    for rows in [table("fresh"), table("extra-pt")]:
        for r in rows:
            i = r["key"], r["velocity"], r["start"]
            assert i[0] in fresh
            m = pt if r["model"] == "Pt" else models[r["model"]]
            assert i not in m
            m[i] = r
    assert len(pt) == 522 and len(base) == 438
    scores = []
    for n, ds in models.items():
        for group, keys in groups:
            if group in ("fresh", "all") and n not in ("Full", "Tense", "FeltNarrow"):
                continue
            for t in sorted({i[2] for i in ds}):
                if group in ("fresh", "all") and t >= 500:
                    continue
                for v in (0, 38, 76, 115):
                    ids = [
                        i
                        for i in ds
                        if i[2] == t and (v == 0 or i[1] == v) and i[0] in keys
                    ]
                    if n == "FeltNarrow" and t == 200 and group != "fresh":
                        continue
                    assert len(ids) == len(keys) * (1 if v else 3), (
                        n,
                        t,
                        group,
                        v,
                        len(ids),
                    )
                    row = {
                        "model": n,
                        "split": group,
                        "start": t,
                        "velocity": v,
                        "count": len(ids),
                    }
                    for c in ("H1", "H2", "H3", "upper", "air"):
                        diff = [ds[i][c] - pt[i][c] for i in ids]
                        row[c + "Mean"] = st.mean(diff)
                        row[c + "MAE"] = st.mean(map(abs, diff))
                        row[c + "Change"] = row[c + "MAE"] - st.mean(
                            abs(base[i][c] - pt[i][c]) for i in ids
                        )
                    scores.append(row)
    output(p / "scores.csv", scores, write)
    rep = table("repeat")
    index = {(r["model"], r["key"], r["gap"], r["source"], r["hit"]): r for r in rep}
    assert len(index) == len(rep) == 972
    old = [
        r
        for r in read(here / "release_tables" / "timbre.csv")
        if r["model"] in ("Pt", "Full")
    ]
    err = max(
        abs(index[r["model"], r["key"], r["gap"], "total", r["hit"]][c] - r[c])
        for r in old
        for c in ["H1", "H2", "H3", "upper"]
    )
    print("earlier 108 rows max dB", err)
    assert len(old) == 108 and err < 1e-5
    for r in table("felt"):
        key = r["model"], r["key"], r["gap"], r["source"], r["hit"]
        assert key not in index
        index[key] = r
    assert len(index) == 1836
    summaries = []
    for n, k, g, s, h in index:
        if h != 1:
            continue
        a = [index[n, k, g, s, i] for i in range(1, 10)]
        d = {"model": n, "key": k, "gap": g, "source": s}
        for c in ("H1", "H3", "upper", "level"):
            late = [r[c] for r in a[3:]]
            d[c + "Late"] = st.mean(late)
            d[c + "Change"] = st.mean(late) - a[0][c]
            d[c + "SD"] = st.pstdev(late)
            if c != "level":
                d[c + "BandChange"] = (
                    d[c + "Change"] + st.mean(r["level"] for r in a[3:]) - a[0]["level"]
                )
        summaries.append(d)
    output(p / "repeat-summary.csv", summaries, write)
    for name, count in [
        ("modes", 48),
        ("images", 45),
        ("node", 108),
        ("basis", 5),
        ("check", 36),
        ("cross", 495),
        ("screen", 396),
        ("foot", 288),
        ("joint", 432),
        ("matrixfit", 120),
    ]:
        assert len(table(name)) == count, name
    assert max(r["error"] for r in table("modes")) < 1e-6
    assert max(r["nativeError"] for r in table("check")) < -100
    assert max(max(r["massError"], r["eigenError"]) for r in table("basis")) < 1e-10
    for stem, names in [("return", 7), ("force", 6), ("share", 4)]:
        raw = table(stem)
        assert len(raw) == 54 * names
        for r in raw:
            if r["model"] in ("Replay", "Full") or r["hit"] == 1:
                ref = index["Full", r["key"], r["gap"], "total", r["hit"]]
                for col in ("H1", "H3", "level", "upper"):
                    assert abs(ref[col] - r[col]) < 1e-5, (col, ref, r)
    pooled = []
    for n in dict.fromkeys(i[0] for i in index):
        ids = [i for i in index if i[0] == n and i[3] == "total" and i[4] >= 4]
        assert len(ids) == 36
        row = {"model": n}
        for c in ("H1", "H3", "upper"):
            d = [index[i][c] - index[("Pt", *i[1:])][c] for i in ids]
            row[c + "Mean"] = st.mean(d)
            row[c + "MAE"] = st.mean(map(abs, d))
        pooled.append(row)
    output(p / "repeat-errors.csv", pooled, write)
    felt = table("felt")
    assert len(felt) == 864
    for r in felt:
        if r["source"] == "total" and r["hit"] == 1 and r["key"] in (64, 67, 68, 70):
            assert r["upper"] < 0
    print("OK")


if __name__ == "__main__":
    verify(
        Path(sys.argv[1]) if len(sys.argv) > 1 else here / "path_tables",
        "--write" in sys.argv,
    )
