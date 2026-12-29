"""Rebuild tables and verify archived aggregate measurements using the standard library."""

import csv
import json
from math import isfinite, log2
from pathlib import Path
from statistics import median

root = Path(__file__).resolve().parent


def read(file):
    with (root / file).open() as stream:
        for item in csv.DictReader(stream):
            if item.get("mode", "normal") not in ("normal", *map(str, range(10))):
                continue
            row = {k: float(v) for k, v in item.items() if v != "normal"}
            assert all(map(isfinite, row.values()))
            yield row


def keyed(file, *keys):
    out = {}
    for row in read(file):
        index = tuple(row[k] for k in keys)
        assert index not in out
        out[index] = row
    return out


def label(n):
    return ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"][
        n % 12
    ] + str(n // 12 - 1)


def write(file, lines):
    (root / file).write_text("\n".join(lines) + "\n")


paths = keyed("paths.csv", "id", "key")
bench = keyed("bench.csv", "id")
assert len(paths) == 126 and len(bench) == 80
index = ["experiment,table,selection"]
for n in range(1533, 1701):
    if 1571 <= n <= 1650:
        row = bench[n,]
        assert abs(row["balance_j"]) < 1e-12 and row["launch_m_s"] >= 0
        index.append(f"{n},bench.csv,id={n}")
    else:
        keys = [87, 99] if n < 1571 else [[48, 79, 85, 87, 99][(n - 1651) // 10]]
        for k in keys:
            row = paths[n, k]
            assert row["hammer_j"] > 0 and min(row["before_j"], row["after_j"]) >= 0
        index.append(f"{n},paths.csv,id={n}")

old, new = [
    keyed(file, "tune", "v", "k") for file in ("../pitch1531/1531.csv", "1750.csv")
]
conditions = [(440, 38), (440, 76), (440, 115), (442, 76)]
assert old.keys() == new.keys() == {(*c, k) for c in conditions for k in range(21, 109)}
lines = [
    "# 1750　高音の打ち始めと再打鍵",
    "",
    "[試験条件](README.md) ｜ [単音](1750.csv) ｜ [連打](strikes.csv) ｜ [位相](phase.csv)",
    "",
    "## 基音の誤差",
    "",
    "50〜1140 msのピークから求めた絶対値。各行88鍵、単位はセント。",
    "",
    "|A4 Hz|強さ|中央値|最大|鍵|",
    "|---:|---:|---:|---:|---|",
]
for t, v in conditions:
    errors = {}
    for k in range(21, 109):
        r = new[t, v, k]
        assert (
            r["dist"] > 0
            and abs(1200 * log2(r["peak"] / r["target"]) - r["cents"]) < 0.0001
        )
        errors[k] = abs(r["cents"])
    top = max(errors, key=errors.get)
    assert errors[top] < 1
    lines.append(
        f"|{t}|{v}|{median(errors.values()):.3f}|{errors[top]:.3f}|{label(top)}|"
    )

lines += [
    "",
    "## 打鍵間隔を少しずつ延ばす",
    "",
    "強さ72。最初の35 msの音量を初打と4打目で比較。正なら4打目が大きい。",
    "",
    "|鍵|180 msからの追加 ms|1531 dB|1750 dB|",
    "|---|---:|---:|---:|",
]
a, b = [keyed(f + "phase.csv", "key", "extra_frames") for f in ("../metal1532/", "")]
assert a.keys() == b.keys() and len(b) == 18
for k, j in sorted(b):
    before, after = a[k, j]["change_db"], b[k, j]["change_db"]
    if not j:
        assert 0 < after < before
    lines.append(f"|{label(int(k))}|{j / 48:.3f}|{before:+.2f}|{after:+.2f}|")
# Plot actual sample offsets, with a separate x scale for each key.
graph = [
    '<svg xmlns="http://www.w3.org/2000/svg" width="960" height="418" viewBox="0 0 960 418" role="img" aria-label="Fourth strike versus first in dB for models 1531 and 1750, at 180 ms plus a fraction of a period">',
    '<rect width="960" height="418" fill="#fbfaf7"/>',
    '<g fill="#213247" font-family="sans-serif" font-size="15">',
    '<text x="38" y="40" font-size="23" font-weight="bold">Fourth strike relative to the first  (dB)</text>',
]
for k, x, limit in [(87, 72, 0.8), (99, 535, 0.4)]:
    graph.append(
        f'<text x="{x}" y="86" font-size="20" font-weight="bold">{label(k)}</text>'
    )
    for d in range(-4, 7, 2):
        y = 236 - d * 21
        color = "#8c928f" if d == 0 else "#e1e0d9"
        graph.append(
            f'<path d="M{x} {y}h388" stroke="{color}"/><text x="{x - 14}" y="{y + 5}" text-anchor="end">{d}</text>'
        )
    for i in range(5):
        graph.append(
            f'<text x="{x + 95 * i}" y="350" text-anchor="middle">{180 + limit * i / 4:.1f}</text>'
        )
    for number, (model, group, color) in enumerate(
        [(1531, a, "#97600e"), (1750, b, "#006d70")]
    ):
        points = [
            (x + 380 * j / 48 / limit, 236 - group[n, j]["change_db"] * 21)
            for n, j in sorted(group)
            if n == k
        ]
        if k == 87:
            left = 701 + 116 * number
            graph.append(
                f'<path d="M{left} 33h28" stroke="{color}" stroke-width="3"/><text x="{left + 37}" y="39">{model}</text>'
            )
        coords = " ".join(f"{px:.1f},{py:.1f}" for px, py in points)
        graph.append(
            f'<polyline points="{coords}" fill="none" stroke="{color}" stroke-linejoin="round" stroke-width="2.8"/>'
        )
        for px, py in points:
            graph.append(
                f'<circle cx="{px:.1f}" cy="{py:.1f}" r="4" fill="{color}" stroke="#fbfaf7" stroke-width="1.2"/>'
            )
graph += [
    '<text x="480" y="393" font-size="16" text-anchor="middle">Time between strikes (ms)   ·   MIDI velocity 72   ·   First 35 ms of each attack</text>',
    "</g></svg>",
]
write("phase.svg", graph)
a, b = [
    keyed(f + "strikes.csv", "key", "velocity", "period", "hit")
    for f in ("../metal1532/", "")
]
assert (
    a.keys()
    == b.keys()
    == {
        (k, v, p, i)
        for k in (79, 85, 87, 92, 99, 100)
        for v in (72, 105)
        for p in (180, 300)
        for i in range(1, 5)
    }
)
lines += [
    "",
    "## 6鍵での差",
    "",
    "1750から1531を引いた値。上側は45 ms内で基音の1.5倍を超える帯域が全体に占める比率の変化。音量と帯域比はdB。",
    "",
    "|鍵|強さ|間隔 ms|初打 0〜35 ms|初打 40〜110 ms|初打 上側|4打目 0〜35 ms|",
    "|---|---:|---:|---:|---:|---:|---:|",
]
for k, v, t, j in sorted(b):
    if j != 1:
        continue
    diff = []
    for h, col in [(1, "attack"), (1, "body"), (1, "upper"), (4, "attack")]:
        key = (k, v, t, h)
        diff.append(b[key][col] - a[key][col])
    lines.append(
        f"|{label(int(k))}|{v:g}|{t:g}|" + "|".join(f"{x:+.2f}" for x in diff) + "|"
    )

lines += [
    "",
    "## 全88鍵",
    "",
    "中打76、440 Hz。初期と後半は左右合算の音量差（1750 − 1531、dB）。後半は450 msの離鍵まで。",
    "",
    "|番号|鍵|基音 Hz|誤差 cent|初期 0〜30 ms|後半 180〜450 ms|",
    "|---:|---|---:|---:|---:|---:|",
]
for k in range(21, 109):
    n = 1701 + (k - 21) // 2
    if k % 2:
        index.append(f"{n},1750.csv,k={k}/{k + 1}")
    p, r = old[440, 76, k], new[440, 76, k]
    lines.append(
        f"|{n}|{label(k)}|{r['peak']:.3f}|{r['cents']:+.3f}|{r['lrtap'] - p['lrtap']:+.2f}|{r['lrtail'] - p['lrtail']:+.2f}|"
    )
for n, item in enumerate(
    [
        "strikes.csv,72/105",
        "phase.csv,87/99",
        "clock.csv,6 rates",
        "pedal.csv,5x5",
        "burst.csv,88 keys",
        "performance.txt,4097 strikes",
    ],
    1745,
):
    index.append(f"{n},{item}")
assert list(range(1533, 1751)) == [int(line.split(",")[0]) for line in index[1:]]
write("index.csv", index)
write("results.md", lines)


# Treat archived output as evidence only when the full matrix is present.
def rows(name):
    with (root / name).open() as stream:
        return list(csv.DictReader(stream))


clock = rows("clock.csv")
assert [int(r["rate"]) for r in clock] == [44100, 48000, 88200, 96000, 176400, 192000]
assert all(
    r["exact1750"] == r["exact1531"] == "true" and int(r["minimum"]) > 0 for r in clock
)
pedal = rows("pedal.csv")
assert len(pedal) == 25 and {(r["pattern"], r["pedal"]) for r in pedal} == {
    (s, c)
    for s in ("low", "chord", "octave", "high", "all")
    for c in ("none", "half", "sustain", "sostenuto", "soft")
}
assert all(
    r["exact"] == r["panic_zero"] == "true" and float(r["peak"]) > 0 for r in pedal
)
burst = list(read("burst.csv"))
assert [r["model"] for r in burst] == [1531, 1750, 1750, 1531, 1531, 1750]
assert min(r["min_frames"] for r in burst) > 0
assert all(new[key] == old[key] for key in new if key[2] <= 78)

summary, *probes = (root / "performance.txt").read_text().splitlines()
assert json.loads(summary)["notes"] == 4097
assert len(probes) == 2
for line, k, size in zip(probes, [87, 99], [373, 296], strict=True):
    key, values = line.split(" ", 1)
    data = json.loads(values)
    assert int(key) == k and data["all"][0] == size
    assert 0 < data["plus"][2] - data["minus"][2] < {87: 7.62, 99: 6.36}[k]

again = list(read("recheck.csv"))
assert [r["model"] for r in again] == [r["model"] for r in burst]
assert min(r["min_frames"] for r in again) > 0
