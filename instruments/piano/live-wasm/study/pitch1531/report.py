"""Summarise production microphone data for the equal-temperament preset."""

import csv
from math import isfinite, log2
from pathlib import Path
from statistics import median

here = Path(__file__).resolve().parent


def read(path):
    data = {}
    with path.open() as fp:
        for row in csv.DictReader(fp):
            r = {k: float(x) for k, x in row.items()}
            ident = (r["tune"], r["v"], r["k"])
            assert ident not in data and all(map(isfinite, r.values()))
            assert (
                r["dist"] > 0
                and abs(r["cents"] - 1200 * log2(r["peak"] / r["target"])) < 0.0001
            )
            data[ident] = r
    return data


def label(k):
    return ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"][
        k % 12
    ] + str(k // 12 - 1)


old = read(here.parent / "pitch1530" / "1527.csv")
new = read(here / "1531.csv")
conditions = [(440, 38), (440, 76), (440, 115), (442, 76)]
assert (
    old.keys()
    == new.keys()
    == {(t, v, k) for t, v in conditions for k in range(21, 109)}
)
lines = [
    "# 1531　12平均律からの差",
    "",
    "[実験条件と解釈](README.md) ｜ [全352打](1531.csv) ｜ [1527の測定](../pitch1530/keys.md)",
    "",
    "打鍵後50〜1140 msの基音付近のピークを使用。差はセント、半音が100。絶対値の中央値と最大値は各88鍵で計算した。",
    "",
    "|A4 Hz|強さ|1527 中央値|1531 中央値|1531 最大|最大の鍵|",
    "|---:|---:|---:|---:|---:|---|",
]


def errors(rows, t, v):
    return [abs(rows[t, v, k]["cents"]) for k in range(21, 109)]


for t, v in conditions:
    diff = errors(new, t, v)
    assert max(diff) < 1
    lines.append(
        f"|{t}|{v}|{median(errors(old, t, v)):.3f}|{median(diff):.3f}|{max(diff):.3f}|{label(21 + diff.index(max(diff)))}|"
    )
lines.extend(
    [
        "",
        "## 鍵ごとの結果",
        "",
        "Hzは440 Hz設定の中打。最後の2列は1527からの変化（dB）。初期は20〜180 ms、後半は180〜450 ms。※ は中打の基音が第2・第3部分音の強い方より15 dB以上弱い。",
        "",
        "|鍵|目標 Hz|実測 Hz|1527 中打|1531 弱打|中打|強打|442 中打|初期差|後半差|",
        "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|",
    ]
)
for k in range(21, 109):
    a, b = old[440, 76, k], new[440, 76, k]
    values = (
        [a["cents"]]
        + [new[t, v, k]["cents"] for t, v in conditions]
        + [b[c] - a[c] for c in ("lrrms", "lrtail")]
    )
    flag = "※" if b["h1rel"] <= -15 else ""
    lines.append(
        f"|{label(k)}{flag}|{b['target']:.3f}|{b['peak']:.3f}|"
        + "|".join("0.00" if abs(x) < 0.005 else f"{x:+.2f}" for x in values)
        + "|"
    )
(here / "keys.md").write_text("\n".join(lines) + "\n")
