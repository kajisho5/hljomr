"""Validate measurement coverage and assemble the 88-key tuning sheet."""

import csv
from math import isfinite, log2
from pathlib import Path
from statistics import median

here = Path(__file__).resolve().parent
keys = range(21, 109)
velocities = (38, 76, 115)


def load(name, *fields):
    data = {}
    with (here / (name + ".csv")).open() as file:
        for line in csv.DictReader(file):
            row = {k: float(x) for k, x in line.items() if x != ""}
            assert all(map(isfinite, row.values()))
            ident = tuple(row[k] for k in fields)
            assert ident not in data
            data[ident] = row
    return data


def note(k):
    return ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"][
        k % 12
    ] + str(k // 12 - 1)


live = load("1527", "tune", "v", "k")
old = load("1400", "tune", "v", "k")
strings = load("strings", "tune", "k")
ref = load("iowa", "k", "v")
long = load("long", "k", "n")
assert (
    len(live) == 352
    and len(old) == 88
    and len(strings) == 176
    and len(ref) == 255
    and len(long) == 116
)
assert set(long) == {
    (k, n)
    for k in (*range(21, 37), 44, 45, 48, 57, 58, 59, 60, 69, 72, 79, 80, 81, 84)
    for n in range(1, 5)
}
for (a, v, k), row in list(live.items()) + list(old.items()):
    assert row["dist"] > 0
    assert abs(row["target"] - a * 2 ** ((k - 69) / 12)) < 1e-6
    assert abs(row["cents"] - 1200 * log2(row["peak"] / row["target"])) < 0.0001
    if k == 69:
        assert abs(row["peak"] - a) < 0.1


def reference(k):
    # Remove the recording's A4 offset separately in each dynamic layer.
    candidates = sorted(
        row["cents"] - ref[69, v]["cents"]
        for (key, v), row in ref.items()
        if key == k and row["dist"] >= 1 and row["h1rel"] >= -20
    )
    if len(candidates) < 2:
        return None
    if candidates[-1] - candidates[0] <= 5:
        return median(candidates)
    if len(candidates) == 3:
        a, b, c = candidates
        if b - a <= 5 < c - b:
            return (a + b) / 2
        if c - b <= 5 < b - a:
            return (b + c) / 2
    return None


def signed(x):
    return "—" if x is None else f"{x:+.1f}" if abs(x) >= 0.05 else "0.0"


mid = {k: live[440, 76, k] for k in keys}
with (here / "paths.csv").open() as file:
    paths = list(csv.DictReader(file))
assert len(paths) == 32
for k in (21, 45, 57, 58, 59, 60, 69, 84):
    group = {r["path"]: r for r in paths if int(r["k"]) == k}
    assert set(group) == {"source", "L", "R", "LR"}
    for r in group.values():
        assert abs(float(r["late"]) - float(r["early"]) - float(r["shift"])) < 0.0002
    for t in ("early", "late"):
        assert abs(float(group["LR"][t]) - mid[k][t]) < 0.001

lines = [
    "# 1527 全88鍵の調律と初期音量",
    "",
    "[測り方と判定の限界](README.md) ｜ [1527 全条件](1527.csv) ｜ [録音の推定値](iowa.csv) ｜ [弦の設定](strings.csv)",
    "",
    "基準はA4＝440 Hz。Hzは中打の基音付近のピーク。弦中心、弱・中・強、1400中は平均律からの差（セント）。半音は100セント。録音列だけは各強度の録音のA4をゼロにした参考値。— は判定保留。",
    "",
    "後−前は中打の後半と前半のピーク差、幅は1オクターブ下との間隔から1200を引いた値（セント）。初期は中打の20〜180 msの左右平均パワー（dB）。※ は基音が第2・第3部分音の強い方より15 dB以上弱く、音程判断に注意。",
    "",
    "|鍵|MIDI|Hz|弦中心|弱|中|強|後−前|幅|1400中|録音|初期|",
    "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|",
]
for k, m in mid.items():
    assert abs(strings[440, k]["centre"] - strings[442, k]["centre"]) < 0.001
    assert abs(live[442, 76, k]["cents"] - m["cents"]) < 3
    flag = "※" if m["h1rel"] <= -15 else ""
    octave = m["cents"] - mid[k - 12]["cents"] if k >= 33 else None
    values = [
        strings[440, k]["centre"],
        *(live[440, v, k]["cents"] for v in velocities),
        m["late"] - m["early"],
        octave,
        old[440, 76, k]["cents"],
        reference(k),
    ]
    lines.append(
        f"|{note(k)}{flag}|{k}|{m['peak']:.2f}|"
        + "|".join(map(signed, values))
        + f"|{m['lrrms']:.1f}|"
    )
lines.extend(
    [
        "",
        "## A4をそろえた録音との比較",
        "",
        "1527も中打のA4の偏差を差し引く。比較できた各鍵で1527から録音を引き、その中央値を示す。",
        "",
        "|音域|比較鍵数|差（セント）|",
        "|---|---:|---:|",
    ]
)
for lo, hi in [(21, 35), (36, 47), (48, 59), (60, 71), (72, 83), (84, 95), (96, 108)]:
    delta = [
        mid[k]["cents"] - mid[69]["cents"] - reference(k)
        for k in range(lo, hi + 1)
        if reference(k) is not None
    ]
    lines.append(f"|{note(lo)}〜{note(hi)}|{len(delta)}|{signed(median(delta))}|")
lines.extend(
    [
        "",
        "## 初期音量と打音",
        "",
        "各音域の中央値。打音差は鍵ごとの0〜30 msと20〜180 msの差。両区間は10 ms重なる。",
        "",
        "|音域|強さ|初期 dB|打音差 dB|",
        "|---|---:|---:|---:|",
    ]
)
for lo, hi in [(72, 83), (84, 95), (96, 108)]:
    for v in velocities:
        group = [live[440, v, k] for k in range(lo, hi + 1)]
        level = median(m["lrrms"] for m in group)
        tap = median(m["lrtap"] - m["lrrms"] for m in group)
        lines.append(f"|{note(lo)}〜{note(hi)}|{v}|{level:.1f}|{tap:+.1f}|")
(here / "keys.md").write_text("\n".join(lines) + "\n")

# Keep raw peaks and nominal tuning distinct, including weak fundamentals.
svg = [
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 430" role="img" aria-label="Tuning relative to A4 across the keyboard, cents">',
    '<rect width="1000" height="430" fill="#fcfaf5"/>',
    '<g font-family="sans-serif" font-size="15" fill="#20304a">',
    '<text x="39" y="32" font-size="20" font-weight="bold">1527    /    Pitch relative to A4    ·    cents</text>',
]


def x(k):
    return 64 + 10 * (k - 21)


def y(c):
    return round(308 - 4 * c, 2)


for c in range(-20, 61, 10):
    color = "#788191" if c == 0 else "#dcdad4"
    svg.append(
        f'<path d="M56 {y(c)}H956" stroke="{color}"/><text x="42" text-anchor="end" y="{y(c) + 5}">{c}</text>'
    )
for k in [21, *range(36, 109, 12), 69]:
    svg.append(
        f'<path d="M{x(k)} 62V390" stroke="#dcdad4"/><text x="{x(k)}" y="414" text-anchor="middle">{note(k)}</text>'
    )
for field, color, label, pos in [
    ("stretch", "#828282", "Stiffness alone", 62),
    ("centre", "#175599", "String centre", 268),
    ("cents", "#a73314", "Mic peak", 453),
]:
    vals = [
        mid[k][field] - mid[69][field]
        if field == "cents"
        else strings[440, k][field] - strings[440, 69][field]
        for k in keys
    ]
    points = " ".join(f"{x(k)},{y(c)}" for k, c in zip(keys, vals, strict=True))
    svg.append(f'<text x="{pos}" y="54" fill="{color}">{label}</text>')
    if field != "cents":
        svg.append(
            f'<polyline points="{points}" fill="none" stroke="{color}" stroke-width="2.5"/>'
        )
    else:
        for k, c in zip(keys, vals, strict=True):
            fill = "white" if mid[k]["h1rel"] <= -15 else color
            svg.append(
                f'<circle cx="{x(k)}" cy="{y(c)}" r="2.6" fill="{fill}" stroke="{color}"/>'
            )
svg.append('<text x="644" y="54" fill="#007561">Steinway B · selected peaks</text>')
for k in keys:
    c = reference(k)
    if c is not None:
        svg.append(
            f'<path d="M{x(k) - 3} {y(c)}h6m-3 -3v6" stroke="#007561" stroke-width="2"/>'
        )
svg.append("</g></svg>")
(here / "tuning.svg").write_text("\n".join(svg) + "\n")
