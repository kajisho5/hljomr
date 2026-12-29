"""Check the experiment matrix and summarize the repeated-note runs."""

import csv
from itertools import product
from math import isfinite
from pathlib import Path
from statistics import median

here = Path(__file__).resolve().parent
names = {79: "G5", 85: "C♯6", 87: "D♯6", 92: "G♯6", 99: "D♯7", 100: "E7"}
modes = ["normal", "previous", "quiet", "rail", "projection", "felt"]
with (here / "strikes.csv").open() as f:
    rows = {}
    for r in csv.DictReader(f):
        key, v, t, hit = (int(r.pop(x)) for x in ["key", "velocity", "period", "hit"])
        index = key, v, t, r.pop("mode"), hit
        assert index not in rows
        rows[index] = {k: float(value) for k, value in r.items()}
        assert all(isfinite(x) for x in rows[index].values())
assert set(rows) == set(product(names, [72, 105], [180, 300], modes, range(1, 5)))


def read(k, v, t, mode, hit, field="attack"):
    return rows[k, v, t, mode, hit][field]


def change(k, v, t, mode, field="attack"):
    return read(k, v, t, mode, 4, field) - read(k, v, t, mode, 1, field)


lines = [
    "# 1532　連打と打音の測定結果",
    "",
    "[測定方法](README.md) ｜ [全条件](strikes.csv) ｜ [位相の比較](phase.csv)",
    "",
    "## 4打目と初打の差",
    "",
    "最初の35 msのレベル差（dB）。正の数は4打目の方が強い。最後の列は1531の180 ms間隔で基音の1.5倍より高い帯域が全体に占める比率の変化。",
    "",
    "|鍵|強さ|1527・180 ms|1531・180 ms|1527・300 ms|1531・300 ms|上側帯域の比率差 dB|",
    "|---|---:|---:|---:|---:|---:|---:|",
]
for k, v in product(names, [72, 105]):
    for mode in modes:
        assert read(k, v, 180, mode, 1) == read(k, v, 300, mode, 1)
    values = [
        change(k, v, t, m) for t, m in product([180, 300], ["previous", "normal"])
    ]
    values.append(change(k, v, 180, "normal", "upper"))
    lines.append(f"|{names[k]}|{v}|" + "|".join(f"{n:+.2f}" for n in values) + "|")
lines.extend(
    [
        "",
        "## 各設定と1531標準の差",
        "",
        "各設定96窓。初打は間隔によらず同じなので84窓に絞った。波形差は標準を引いた信号の実効値を標準の実効値で割った値。単位はdB。",
        "",
        "|設定|波形差の最大|打音レベル差の絶対値の最大|上側帯域比の差の中央値|",
        "|---|---:|---:|---:|",
    ]
)
for m, title in [
    ("quiet", "機構音なし"),
    ("rail", "機構音と540 Hzを停止"),
    ("projection", "1640 Hzの経路を停止"),
    ("felt", "フェルトを柔らかく"),
]:
    ix = [
        (k, v, t, h) for k, v, t, mode, h in rows if mode == m and (t == 180 or h != 1)
    ]
    assert len(ix) == 84
    residual = max(read(k, v, t, m, h, "difference") for k, v, t, h in ix)
    level = max(
        abs(read(k, v, t, m, h) - read(k, v, t, "normal", h)) for k, v, t, h in ix
    )
    upper = median(
        read(k, v, t, m, h, "upper") - read(k, v, t, "normal", h, "upper")
        for k, v, t, h in ix
    )
    lines.append(f"|{title}|{residual:.2f}|{level:.4f}|{upper:+.3f}|")
with (here / "phase.csv").open() as f:
    variants = list(csv.DictReader(f))
assert len(variants) == 18
lines.extend(
    [
        "",
        "## 180 msから間隔を少しずつ延ばす",
        "",
        "D♯6とD♯7を強さ72で比較。各音の基音の約1周期を8等分し、最も近いサンプルに丸めた。",
        "",
        "|鍵|追加時間 ms|4打目と初打の差 dB|",
        "|---|---:|---:|",
    ]
)
for k in [87, 99]:
    grid = [r for r in variants if int(r["key"]) == k]
    hz = 440 * 2 ** ((k - 69) / 12)
    assert [int(r["extra_frames"]) for r in grid] == [
        round(48000 / hz * j / 8) for j in range(9)
    ]
    for r in grid:
        extra = int(r["extra_frames"])
        d = float(r["change_db"])
        assert abs(float(r["first_db"]) - read(k, 72, 180, "normal", 1)) < 0.0001
        assert abs(float(r["fourth_db"]) - float(r["first_db"]) - d) < 0.0001
        if not extra:
            assert abs(change(k, 72, 180, "normal") - d) < 0.0001
        lines.append(f"|{names[k]}|{extra / 48:.3f}|{d:+.2f}|")
(here / "results.md").write_text("\n".join(lines) + "\n")

svg = [
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 340" role="img" aria-label="Fourth attack level relative to the first as repeat spacing changes">',
    '<rect width="800" height="340" fill="#fbfaf7"/>',
    '<g font-family="sans-serif" font-size="14" fill="#213247">',
    '<text x="42" y="32" font-size="20" font-weight="bold">1531   /   Fourth attack relative to first   ·   dB</text>',
    '<text x="400" y="325" text-anchor="middle">Interval between successive strikes (ms)</text>',
]
for n in range(-4, 7, 2):
    y = 184 - 21 * n
    color = "#778197" if n == 0 else "#dedad2"
    svg.append(
        f'<path d="M65 {y}H768" stroke="{color}"/><text x="50" y="{y + 5}" text-anchor="end">{n}</text>'
    )
for n in range(9):
    x = 76 + 84 * n
    svg.append(f'<text x="{x}" y="295" text-anchor="middle">{180 + 0.1 * n:.1f}</text>')
for k, color, x in [(87, "#065d92", 595), (99, "#b64926", 688)]:
    svg.append(
        f'<text x="{x}" y="32" font-size="17" font-weight="bold" fill="{color}">D#{k // 12 - 1}</text>'
    )
    pts = [
        (
            round(76 + 840 * int(r["extra_frames"]) / 48, 2),
            round(184 - 21 * float(r["change_db"]), 2),
        )
        for r in variants
        if int(r["key"]) == k
    ]
    points = " ".join(f"{xx},{yy}" for xx, yy in pts)
    svg.append(
        f'<polyline points="{points}" fill="none" stroke="{color}" stroke-width="2"/>'
    )
    for xx, yy in pts:
        svg.append(f'<circle cx="{xx}" cy="{yy}" r="4" fill="{color}"/>')
svg.append("</g></svg>")
(here / "phase.svg").write_text("\n".join(svg) + "\n")
