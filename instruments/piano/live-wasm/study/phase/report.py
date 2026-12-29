"""Aggregate committed figures. The full score uses the same 255 observations as 1200."""

import csv
from collections import Counter
from math import isfinite
from pathlib import Path
from statistics import mean

root = Path(__file__).resolve().parent


def read(name):
    with (root / (name + ".csv")).open() as f:
        return list(csv.DictReader(f))


def write(name, header, rows):
    with (root / (name + ".csv")).open("w") as f:
        out = csv.writer(f, lineterminator="\n")
        out.writerow(header.split())
        out.writerows(rows)


def key(r):
    return int(r["key"]), int(r["v"])


def compare():
    ref = {key(r): r for r in read("../frame/keys") if r["use"] == "measured"}
    measured = read("all")
    cur = {key(r): r for r in measured if (r["side"] == "L") == (int(r["key"]) < 60)}
    assert len(measured) == 528 and len(cur) == 264 and len(ref) == 255
    assert all(
        float(cur[k, 38]["rms"]) < float(cur[k, 76]["rms"]) < float(cur[k, 115]["rms"])
        for k in range(21, 109)
    )
    cols = ["upper", "attack", "body", "late", "tail"]
    old = {key(r): r for r in read("../frame/keys")}
    write(
        "keys",
        "key v use "
        + " ".join(m + "_" + c for m in ["recorded", "1200", "1300"] for c in cols),
        [
            [
                *k,
                old[k]["use"],
                *[old[k][m + "_" + c] for m in ["recorded", "1200"] for c in cols],
                *[cur[k][c] for c in cols],
            ]
            for k in sorted(cur)
        ],
    )
    summary = []
    for l, h in [(21, 108), (21, 76), (77, 108), (77, 85), (86, 94), (95, 108)]:
        for v in [0, 38, 76, 115]:
            ix = [p for p in ref if l <= p[0] <= h and v in (0, p[1])]
            for c in cols:
                old = [
                    abs(float(ref[p]["1200_" + c]) - float(ref[p]["recorded_" + c]))
                    for p in ix
                ]
                new = [
                    abs(float(cur[p][c]) - float(ref[p]["recorded_" + c])) for p in ix
                ]
                assert all(map(isfinite, new))
                plus = sum(a > b for a, b in zip(old, new))
                minus = sum(a < b for a, b in zip(old, new))
                summary.append(
                    [
                        l,
                        h,
                        v,
                        len(ix),
                        c,
                        round(mean(old), 4),
                        round(mean(new), 4),
                        plus,
                        minus,
                        len(ix) - plus - minus,
                    ]
                )
                if h == 76 and v == 0:
                    drift = max(
                        abs(float(cur[p][c]) - float(ref[p]["1200_" + c])) for p in ix
                    )
                    print("lower range max change", c, round(drift, 4))
    write(
        "summary", "lo hi v n metric error1200 error1300 improved worse equal", summary
    )


def assess():
    rows = {
        n: {
            key(r): r
            for r in read(
                {
                    "ref": "../soft/ref",
                    "floor": "../soft/floor",
                    "before": "../frame/after",
                    "after": "treble",
                }.get(n, n)
            )
        }
        for n in ["ref", "before", "after", "floor"]
    }
    ref = rows["ref"]
    assert len(ref) == 95 and all(
        set(rows[n]) == set(ref) for n in ["before", "after", "floor"]
    )
    windows = [c for c in next(iter(ref.values())) if c.startswith("f")]

    def error(p, c, n):
        return abs(float(rows[n][p][c]) - float(ref[p][c]))

    def above(p, c):
        value = rows["floor"][p][c]
        return value and float(value) >= 10

    result = []
    for label, low, high, vel, cols in [
        ("D6", 86, 86, 0, windows),
        ("D6_ff", 86, 86, 115, windows),
        ("D6_late", 86, 86, 0, windows[8:]),
        ("weak", 77, 108, 38, windows),
        ("late", 77, 108, 38, windows[8:]),
        ("G6", 91, 91, 38, windows),
        ("G6_late", 91, 91, 38, windows[8:]),
        ("Gsharp6", 92, 92, 38, windows),
        ("upper", 77, 108, 0, ["u20"]),
        ("upper_late", 77, 108, 0, ["u200"]),
        ("third", 77, 90, 0, ["h20"]),
        ("third_late", 77, 90, 0, ["h200"]),
        ("third_all", 77, 108, 0, ["h20"]),
    ]:
        for limit in [0] if cols[0].startswith("h") else [0, 10]:
            ix = [
                (p, c)
                for p in ref
                if low <= p[0] <= high and (not vel or p[1] == vel)
                for c in cols
                if not limit or above(p, c)
            ]
            if not ix:
                continue
            old, new = ([error(p, c, n) for p, c in ix] for n in ("before", "after"))
            result.append(
                [
                    label,
                    limit,
                    len(ix),
                    round(mean(old), 4),
                    round(mean(new), 4),
                    sum(a > b for a, b in zip(old, new)),
                    sum(a < b for a, b in zip(old, new)),
                ]
            )
    write("metrics", "set min_contrast_db n error1200 error1300 improved worse", result)


def chords():
    pairs = {(int(r["id"]), r["mic"], int(r["model"])): r for r in read("chords")}
    assert len(pairs) == 108
    out = []
    for mic in ["close", "raised", "under"]:
        for group in ["with_D6", "control"]:
            ids = range(1265, 1280) if group == "with_D6" else range(1280, 1283)
            for ms in [20, 200, 440, 880]:
                for metric in ["rms", "residual", "D6"]:

                    def level(i, m, mic=mic, metric=metric, ms=ms):
                        row = pairs[i, mic, m]
                        return float(row[metric + str(ms)]) - (
                            float(row["D620"]) if metric == "D6" else 0.0
                        )

                    diff = [level(i, 1300) - level(i, 1200) for i in ids]
                    out.append(
                        [
                            mic,
                            group,
                            ms,
                            metric,
                            len(diff),
                            round(mean(diff), 5),
                            round(mean(map(abs, diff)), 5),
                            round(max(map(abs, diff)), 5),
                        ]
                    )
    write(
        "chord_summary", "mic group ms metric n signed_db absolute_db max_abs_db", out
    )


def index():
    rows = []
    for file, first, last, count in [
        ("before", 1201, 1218, 14),
        ("fundamental", 1219, 1248, 3),
        ("second", 1249, 1264, 3),
        ("chords", 1265, 1282, 6),
        ("timing", 1283, 1292, 2),
    ]:
        ids = Counter(int(r["id"]) for r in read(file))
        assert ids == Counter({i: count for i in range(first, last + 1)})
        rows.extend([[i, file + ".csv", i, count] for i in sorted(ids)])
    for i, r in enumerate(read("clock"), 1293):
        assert r["exact1200"] == r["exact1300"] == "true"
        rows.append([i, "clock.csv", r["rate"], 1])
    for i, file, n in [(1299, "all", 528), (1300, "room", 5)]:
        assert len(read(file)) == n
        rows.append([i, file + ".csv", "all", n])
    assert [r[0] for r in rows] == list(range(1201, 1301))
    for file, n in [
        ("scale", 88),
        ("after", 252),
        ("band", 54),
        ("refine", 45),
        ("long", 54),
        ("follow", 324),
        ("perform", 25),
        ("speed", 50),
        ("burst", 2),
        ("midi", 1),
    ]:
        assert len(read(file)) == n
    assert all(float(r["null_db"]) < -90 for r in read("before") + read("after"))
    assert all(r["exact"] == "true" for r in read("perform") + read("speed"))
    assert all(r["panic_zero"] == "true" for r in read("perform"))
    for r in read("burst"):
        assert int(r["hits"]) == 23760 and int(r["minimum"]) > 0
        assert all(int(r[k]) == 0 for k in ["gaps", "quietBlocks", "longest"])
    midi = read("midi")[0]
    assert (
        int(midi["notes"]) == 23760
        and int(midi["longest_silent_frames"]) == 0
        and float(midi["max_gap_frames"]) < 1e-5
    )
    write("index", "id file selector rows", rows)


if __name__ == "__main__":
    compare()
    assess()
    chords()
    index()
