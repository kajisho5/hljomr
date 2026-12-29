"""Private listening index for the supplied MAESTRO files."""

import csv
import json
import sys
from pathlib import Path

import numpy as np

from audit import V, atlas

root = Path(sys.argv[1])
meta = json.loads(Path(sys.argv[2]).read_text())
rows = list(csv.DictReader((root / "passages.csv").open()))
assert len({r["id"] for r in rows}) == len(rows) == 1161
assert sum(int(r["hits"]) for r in rows) == 6175716


def label(r):
    delta = float(r["change_db"]) * np.sign(float(r["residual_db"]))
    if not np.isfinite(delta):
        raise ValueError(r["id"])
    return "逆方向" if delta > 0.25 else "補正方向" if delta < -0.25 else "小変化"


def ms(t):
    m, s = divmod(float(t), 60)
    return f"{int(m):02}:{s:06.3f}"


metrics = {"attack": "打音の実効値", "high": "高域と低域の比", "tail": "余韻と打音の比"}
rechecks = {r["id"]: r for r in csv.DictReader((root / "recheck.csv").open())}
cues = {}
with (root / "Nocturne-1759.csv").open("w", encoding="utf-8-sig", newline="") as f:
    w = csv.writer(f)
    w.writerow(
        "ID 年 作曲者 曲名 開始からの秒数 分秒 音名 鍵番号 MIDI 強さ 検査指標 近傍単音との差dB 1750区間dB 1759区間dB 変化dB 方向 近接打鍵数 全打鍵数 ファイル名 2秒前から1750区間dB 2秒前から1759区間dB 2秒前から変化dB 2秒前から方向".split()
    )
    for r in rows:
        i = r["id"]
        filename = Path(meta["midi_filename"][i]).name
        k = int(r["midi"])
        long = rechecks.get(i)
        extra = (
            [long["before_db"], long["after_db"], long["change_db"], label(long)]
            if long
            else [""] * 4
        )
        w.writerow(
            [
                i,
                meta["year"][i],
                meta["canonical_composer"][i],
                meta["canonical_title"][i],
                r["seconds"],
                ms(r["seconds"]),
                r["key"],
                k - 20,
                k,
                r["velocity"],
                metrics[r["metric"]],
                r["residual_db"],
                r["before_db"],
                r["after_db"],
                r["change_db"],
                label(r),
                r["nearby"],
                r["hits"],
                filename,
                *extra,
            ]
        )
        cues[filename] = [round(float(r["seconds"]) * 48000), k]
        if i in ["215", "509", "584", "630", "744"]:
            cues["m" + i] = cues[filename]
(root / "markers.json").write_text(json.dumps(cues, separators=(",", ":")))
g, h = (atlas(root / filename)[:, V] for filename in ["grid.csv", "post.csv"])
for data in (g, h):
    eligible = np.abs(data[1:-1].copy())
    eligible[25:27, :, 1] = np.nan
    print("mean absolute residual", np.nanmean(eligible, (0, 1)))
for k in [46, 57, 59, 65, 69, 73, 74, 80, 81, 85, 86, 91, 92, 93]:
    print(k, np.round(np.median(g[k - 21], 0), 2), np.round(np.median(h[k - 21], 0), 2))
