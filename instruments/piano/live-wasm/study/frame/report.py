"""Aggregate committed figures. The full score uses the same 255 observations as 1100."""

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
    ref = {key(r): r for r in read("../soft/keys") if r["use"] == "measured"}
    measured = read("all")
    cur = {key(r): r for r in measured if (r["side"] == "L") == (int(r["key"]) < 60)}
    assert len(measured) == 528 and len(cur) == 264 and len(ref) == 255
    assert all(
        float(cur[k, 38]["rms"]) < float(cur[k, 76]["rms"]) < float(cur[k, 115]["rms"])
        for k in range(21, 109)
    )
    cols = ["upper", "attack", "body", "late", "tail"]
    old = {key(r): r for r in read("../soft/keys")}
    write(
        "keys",
        "key v use "
        + " ".join(m + "_" + c for m in ["recorded", "1100", "1200"] for c in cols),
        [
            [
                *k,
                old[k]["use"],
                *[old[k][m + "_" + c] for m in ["recorded", "1100"] for c in cols],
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
                    abs(float(ref[p]["1100_" + c]) - float(ref[p]["recorded_" + c]))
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
                        abs(float(cur[p][c]) - float(ref[p]["1100_" + c])) for p in ix
                    )
                    print("lower range max change", c, round(drift, 4))
    write(
        "summary", "lo hi v n metric error1100 error1200 improved worse equal", summary
    )


def assess():
    rows = {
        n: {
            key(r): r
            for r in read(
                {
                    "ref": "../soft/ref",
                    "floor": "../soft/floor",
                    "before": "../soft/after",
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
    write("metrics", "set min_contrast_db n error1100 error1200 improved worse", result)


def interaction():
    groups = []
    for name, _, levels in [
        ("chords", "residual_late", (0, 4, 7)),
        ("receive", "late_db", (0, 3, 7)),
    ]:
        rows = read(name)
        if name == "receive":
            rows = [r for r in rows if r["held"] == "1"]
        for field in (
            ["residual_attack", "residual_late", "late"]
            if name == "chords"
            else ["early_db", "late_db"]
        ):
            values = {(int(r["id"]), int(r["mask"])): float(r[field]) for r in rows}
            ids = sorted({i for i, m in values})
            for a, b in [(levels[0], levels[1]), (levels[1], levels[2]), (0, 7)]:
                diff = [values[i, b] - values[i, a] for i in ids]
                groups.append(
                    [
                        name,
                        field,
                        a,
                        b,
                        len(ids),
                        round(mean(map(abs, diff)), 6),
                        round(min(diff), 6),
                        round(max(diff), 6),
                    ]
                )
    write(
        "interaction",
        "source metric from_mask to_mask n mean_abs_db min_signed_db max_signed_db",
        groups,
    )


def index():
    result = []
    for name, start, end, n in [
        ("ports", 1101, 1124, 6),
        ("color", 1125, 1148, 3),
        ("chords", 1149, 1172, 3),
        ("receive", 1173, 1180, 12),
        ("timing", 1181, 1190, 2),
    ]:
        ids = Counter(int(r["id"]) for r in read(name))
        assert ids == Counter({i: n for i in range(start, end + 1)})
        if name == "ports":
            assert ids == Counter(int(r["id"]) for r in read("retune"))
        for i in sorted(ids):
            result.append([i, name + ".csv", i, n])
    for i, r in enumerate(read("clock"), 1191):
        assert r["exact1100"] == r["exact1200"] == "true"
        result.append([i, "clock.csv", r["rate"], 1])
    for i, (file, n) in enumerate(
        [("burst", 2), ("midi", 1), ("all", 528), ("room", 5)], 1197
    ):
        assert len(read(file)) == n
        result.append([i, file + ".csv", "all", n])
    assert [r[0] for r in result] == list(range(1101, 1201))
    assert len(read("perform")) == 25 and len(read("speed")) == 50
    assert all(r["exact"] == "true" for r in read("speed") + read("perform"))
    assert all(r["panic_zero"] == "true" for r in read("perform"))
    assert len(read("decay_check")) == 48
    for row in read("burst"):
        assert int(row["hits"]) == 23760 and int(row["minimum"]) > 0
        assert all(int(row[c]) == 0 for c in ("gaps", "quietBlocks", "longest"))
    for row in read("midi") + read("loaded_midi"):
        assert int(row["notes"]) == 23760 and int(row["longest_silent_frames"]) == 0
        assert float(row["max_gap_frames"]) < 1e-5
    write("index", "id file filter rows", result)


if __name__ == "__main__":
    compare()
    assess()
    interaction()
    index()
