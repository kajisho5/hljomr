"""Draw the charts and spectrograms of this study from its CSV files and from the 10 piano and bowed pieces.

usage: figures.py charts OUT | figures.py spectrograms OLD OUT
OLD is a checkout of commit 8b44df8 with its programs built. Needs NumPy, Matplotlib, Pillow and the ffmpeg command.
"""
import csv
import re
import subprocess
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import matplotlib
import numpy as np
from PIL import Image

matplotlib.use("Agg")
import matplotlib.pyplot as plt

from measure import BOWED, RATE, ROOT, program

HERE = Path(__file__).resolve().parent
INK, SOFT, GRID = "#191919", "#666666", "#e4e4e4"
BLUE, ORANGE, GREY = "#257de0", "#f47230", "#9aa0a8"
FONTS = {"en": ["Geist", "DejaVu Sans"], "ja": ["Noto Sans CJK JP"]}
NAMES = {"classical-guitar": ("Classical guitar", "クラシックギター"), "acoustic-guitar": ("Acoustic guitar", "アコースティックギター"),
         "ukulele": ("Ukulele", "ウクレレ"), "mandolin": ("Mandolin", "マンドリン"), "bouzouki": ("Bouzouki", "ブズーキ"),
         "lute": ("Lute", "リュート"), "oud": ("Oud", "ウード"), "banjo": ("Banjo", "バンジョー"), "shamisen": ("Shamisen", "三味線"),
         "biwa": ("Biwa", "琵琶"), "sitar": ("Sitar", "シタール"), "harp": ("Harp", "ハープ"), "harpsichord": ("Harpsichord", "チェンバロ"),
         "zither": ("Zither", "ツィター"), "violin": ("Violin", "バイオリン"), "viola": ("Viola", "ビオラ"), "cello": ("Cello", "チェロ"),
         "double-bass": ("Double bass", "コントラバス"), "viola-da-gamba": ("Viola da gamba", "ヴィオラ・ダ・ガンバ"), "erhu": ("Erhu", "二胡")}


def read(name):
    with (HERE / name).open() as file:
        return list(csv.DictReader(file))


def column(rows, name):
    return np.array([float(r[name]) for r in rows])


def clean(axes, grid="both"):
    axes.grid(True, axis=grid, color=GRID, lw=.8)
    axes.set_axisbelow(True)
    axes.spines[["top", "right"]].set_visible(False)
    for spine in axes.spines.values():
        spine.set_color("#b5b5b5")
    axes.tick_params(colors=SOFT, length=0, pad=6)


def octaves(axes, low=21, high=108):
    """Name every C on a keyboard axis."""
    keys = [k for k in range(low, high + 1) if k % 12 == 0]
    axes.set_xticks(keys, [f"C{k // 12 - 1}" for k in keys])


def plain(axis, values):
    axis.set_ticks(values, [f"{x:g}" for x in values])
    axis.set_ticks([], minor=True)


def decay(say):
    rows = read("leak.csv")
    figure, axes = plt.subplots(figsize=(9, 5.2))
    key = column(rows, "key")
    axes.plot(key, column(rows, "I-086_s"), "o-", color=GREY, lw=1.8, ms=6, mec="white", label=say("I-086", "I-086"))
    axes.plot(key, column(rows, "leak_0.4_s"), "o-", color=BLUE, lw=2.4, ms=7, mec="white", label=say("This study", "今回"))
    real = [r for r in rows if r["upright_s"]]
    axes.plot(column(real, "key"), column(real, "upright_s"), "D", color=ORANGE, ms=9, mec="white",
              label=say("Measured on a small upright piano (Wogram)", "小型アップライトの実測（Wogram）"))
    axes.set(yscale="log", ylabel=say("Time to fall by 20 dB (s)", "20 dB小さくなるまでの時間（秒）"), xlabel=say("Key", "鍵"))
    plain(axes.yaxis, [.2, .5, 1, 2, 4])
    octaves(axes)
    axes.legend(frameon=False, loc="lower left")
    axes.set_title(say("The I-086 piano faded too quickly", "I-086のピアノは、音が消えるのが速すぎた"))
    clean(axes)
    return figure


def felt(say):
    rows = [r for r in read("felt.csv") if r["felt"] != "I-086" and r["velocity"] == "75"]
    figure, axes = plt.subplots(figsize=(9, 5.2))
    for key, real, colour, name in (("60", 7, BLUE, "C4"), ("36", 4, ORANGE, "C2")):
        part = [r for r in rows if r["key"] == key]
        axes.plot(column(part, "felt"), column(part, "highest_partial_khz"), "o-", color=colour, lw=2.4, ms=8, mec="white")
        axes.axhline(real, color=colour, lw=1.4, ls=(0, (4, 3)))
        axes.text(*((1, 7.12) if key == "60" else (1, 3.68)), say(f"{name} on a real piano: about {real} kHz", f"{name}の実測：約{real} kHz"),
                  color=INK, fontsize=12)
        axes.annotate(name, (16, float(part[-1]["highest_partial_khz"])), (12, 0), textcoords="offset points", color=INK,
                      va="center", fontweight="bold")
    axes.axvspan(7.3, 8.8, color="#eef3fa", zorder=0)
    axes.text(8, 1.25, say("this study", "今回"), ha="center", color=SOFT, fontsize=12)
    axes.set(xscale="log", ylim=(1, 8), xlabel=say("Felt stiffness (1 = I-086)", "フェルトの硬さ（I-086が1）"),
             ylabel=say("Highest partial within 60 dB (kHz)", "60 dB以内に残る最も高い倍音（kHz）"))
    plain(axes.xaxis, [1, 2, 4, 6, 8, 12, 16])
    axes.set_title(say("A stiffer felt restores the high partials", "フェルトを硬くすると、足りなかった高い倍音が戻る"))
    clean(axes)
    return figure


def keyboard(say):
    rows = [r for r in read("piano_keys.csv") if r["velocity"] == "75"]
    figure, both = plt.subplots(2, 1, figsize=(9, 6.4), sharex=True, sharey=True)
    for axes, version, colour, name in zip(both, ("before", "after"), (GREY, BLUE), (say("I-086", "I-086"), say("This study", "今回"))):
        part = [r for r in rows if r["version"] == version]
        key, off = column(part, "key"), column(part, "level_db")
        off = off - np.array([np.median(off[max(0, i - 3):i + 4]) for i in range(len(off))])
        axes.bar(key, off, color=colour, width=.72)
        axes.axhline(0, color=SOFT, lw=1)
        top = np.abs(off).argmax()
        axes.set_title(say(f"{name}: largest step {off[top]:+.1f} dB", f"{name}：最大のずれ {off[top]:+.1f} dB"), loc="left", fontsize=14)
        axes.set(ylabel=say("Above or below its\nneighbours (dB)", "まわりの鍵とのずれ\n（dB）"), ylim=(-8, 8))
        clean(axes, "y")
    octaves(both[1])
    both[1].set_xlabel(say("Key", "鍵"))
    return figure


def evenness(say):
    rows = read("levels.csv")
    names = list(NAMES)
    figure, axes = plt.subplots(figsize=(9, 8.6))
    for y, name in enumerate(names):
        part = [r for r in rows if r["instrument"] == name]
        none, old, new = (column(part, f).std() for f in ("uncorrected_db", "before_db", "after_db"))
        axes.plot([min(none, old, new), max(none, old, new)], [y, y], color="#c7cbd1", lw=3, solid_capstyle="round", zorder=1)
        axes.plot(none, y, "o", color="white", ms=8, mec=GREY, mew=1.5, label=say("No correction", "手加減なし") if y == 0 else None)
        axes.plot(old, y, "o", color=GREY, ms=9, mec="white", label=say("I-086", "I-086") if y == 0 else None)
        axes.plot(new, y, "o", color=BLUE, ms=9, mec="white", label=say("This study", "今回") if y == 0 else None)
    axes.set_yticks(range(len(names)), [say(*NAMES[n]) for n in names], color=INK)
    axes.set(ylim=(len(names) + .9, -.6), xlim=(0, None), xlabel=say("Scatter around a smooth curve, standard deviation (dB)", "なめらかな曲線からのばらつき、標準偏差（dB）"))
    axes.legend(frameon=False, loc="lower center", ncol=3)
    axes.set_title(say("The six bowed instruments became even", "弓の6つの楽器で、音量がそろった"))
    clean(axes, "x")
    return figure


def regular(row):
    return abs(float(row["slips_per_period"]) - 1) <= .1 and float(row["regular"]) >= .9


def bows(say):
    rows = read("bows.csv")
    figure, grid = plt.subplots(2, 6, figsize=(13.5, 6.4), sharex=True, sharey="row")
    for (top, low), name in zip(grid.T, BOWED):
        for version, colour in (("before", GREY), ("after", BLUE)):
            forces = ["0.15", "0.35", "0.55", "0.75", "0.95"]
            part = [[r for r in rows if (r["instrument"], r["version"], r["force"]) == (name, version, f)] for f in forces]
            x = [float(f) for f in forces]
            top.plot(x, [100 * np.mean([regular(r) for r in p]) for p in part], "o-", color=colour, lw=2.2, ms=6, mec="white")
            low.plot(x, [np.median([float(r["settle_ms"] or 600) for r in p]) for p in part], "o-", color=colour, lw=2.2, ms=6,
                     mec="white", label=say("I-086", "I-086") if version == "before" else say("This study", "今回"))
        top.set_title(say(*NAMES[name]), fontsize=13)
        top.set_ylim(0, 105)
        low.set_ylim(0, 245)
        low.set_xticks([.15, .55, .95], [say("soft", "弱"), say("medium", "中"), say("loud", "強")])
        clean(top)
        clean(low)
    grid[0, 0].set_ylabel(say("Keys that slip once\nper period (%)", "1周期に1回ずつ滑る\n鍵の割合（%）"))
    grid[1, 0].set_ylabel(say("Time until the slips\nbecome regular (ms)", "滑りが規則正しくなる\nまでの時間（ミリ秒）"))
    figure.legend(*grid[1, 0].get_legend_handles_labels(), loc="lower center", ncol=2, frameon=False)
    figure.suptitle(say("Lighter bowing starts sooner and stays regular", "弓を軽くすると、早く鳴り始め、規則正しさが続く"))
    figure.tight_layout(rect=(0, .06, 1, 1))
    return figure


def search(say):
    rows = read("bow_search.csv")
    figure, grid = plt.subplots(2, 3, figsize=(12, 8), sharex=True, sharey=True)
    for axes, name in zip(grid.flat, BOWED):
        part = [r for r in rows if r["instrument"] == name]
        dots = axes.scatter(column(part, "press1"), column(part, "settle_median_ms").clip(0, 200), c=100 * column(part, "regular"),
                            cmap="viridis", vmin=60, vmax=100, s=70, edgecolor="white", linewidth=1)
        axes.set_title(say(*NAMES[name]), fontsize=14)
        axes.set_ylim(0, 205)
        clean(axes)
    figure.supxlabel(say("Bow force at full strength (1 = theoretical limit)", "最も強く弾くときの弓の力（1が理論上の上限）"), fontsize=14)
    figure.supylabel(say("Median time until the slips become regular (ms)", "滑りが規則正しくなるまでの時間の中央値（ミリ秒）"), fontsize=14)
    figure.tight_layout(rect=(0, 0, .9, .97))
    scale = figure.colorbar(dots, cax=figure.add_axes([.915, .16, .014, .68]))
    scale.set_label(say("Regular notes (%)", "規則正しく鳴った音（%）"))
    scale.outline.set_visible(False)
    figure.suptitle(say("The same 30 random ways to bow each instrument", "同じ30通りの弾き方を、6つの楽器で試した結果"))
    return figure


def charts(out):
    for name, draw in (("decay", decay), ("felt", felt), ("keyboard", keyboard), ("evenness", evenness), ("bows", bows),
                       ("search", search)):
        for language in ("en", "ja"):
            with plt.rc_context({"font.family": FONTS[language], "font.size": 13, "axes.titlesize": 16, "axes.titleweight": "bold",
                                 "figure.titlesize": 17, "figure.titleweight": "bold", "axes.titlepad": 14, "text.color": INK,
                                 "axes.labelcolor": INK, "axes.labelpad": 8}):
                figure = draw((lambda en, ja: en) if language == "en" else (lambda en, ja: ja))
                if name not in ("bows", "search"):
                    figure.tight_layout()
                figure.savefig(out / f"{name}.{language}.png", dpi=150, facecolor="white")
                plt.close(figure)


def loudness(path):
    log = subprocess.run(["ffmpeg", "-hide_banner", "-i", path, "-af", "ebur128", "-f", "null", "-"], capture_output=True,
                         text=True, check=True).stderr
    return float(re.findall(r"I:\s+(-?[\d.]+) LUFS", log)[-1])


def picture(job):
    """One piece, before and after, at equal loudness. The energy of both channels is added."""
    name, old, out = job
    seconds, size, hop = 11, 4096, 480
    pair = []
    for kind, root in (("before", old), ("after", ROOT)):
        sound = out / f"{name}-{kind}.wav"
        who = name if name in BOWED else "piano"
        subprocess.run([*program(root, who), HERE.parent / f"I-086/pieces/{name}.txt", sound], check=True, capture_output=True)
        data = sound.read_bytes()
        x = np.frombuffer(data[data.index(b"data") + 8:], "<f4").reshape(-1, 2).astype(float)[:seconds * RATE]
        x = np.pad(x, ((size // 2, size // 2), (0, 0))) * 10 ** (-loudness(sound) / 20)
        window = np.hanning(size)[:, None]
        pair.append(np.array([(np.abs(np.fft.rfft(x[i:i + size] * window, axis=0)) ** 2).sum(1)
                              for i in range(0, len(x) - size, hop)]).T)
        sound.unlink()
    top = max(p.max() for p in pair)
    for kind, power in zip(("before", "after"), pair):
        level = 10 * np.log10(power / top + 1e-12)[:int(8000 * size / RATE) + 1]
        figure = plt.figure(figsize=(7.6, 3.4), dpi=140, facecolor="#101014")
        axes = figure.add_axes([.1, .18, .79, .77])
        image = axes.imshow(level, origin="lower", aspect="auto", vmin=-80, vmax=0, cmap="magma", interpolation="bilinear",
                            extent=[0, level.shape[1] * hop / RATE, 0, 8])
        axes.set(yticks=[0, 2, 4, 6, 8])
        axes.set_xlabel("Time (s)", color="#d6d9de", fontsize=13)
        axes.set_ylabel("Frequency (kHz)", color="#d6d9de", fontsize=13)
        scale = figure.colorbar(image, cax=figure.add_axes([.905, .18, .018, .77]), ticks=[0, -20, -40, -60, -80])
        scale.ax.set_yticklabels(["0 dB", "−20", "−40", "−60", "−80"])
        for a in (axes, scale.ax):
            a.tick_params(colors="#d6d9de", labelsize=12, length=0)
        scale.outline.set_visible(False)
        for spine in axes.spines.values():
            spine.set_visible(False)
        figure.canvas.draw()
        Image.fromarray(np.asarray(figure.canvas.buffer_rgba())[..., :3]).save(out / f"{name}-{kind}.webp", quality=82, method=6)
        plt.close(figure)


if __name__ == "__main__":
    if sys.argv[1] == "charts":
        charts(Path(sys.argv[2]))
    else:
        jobs = [(n, Path(sys.argv[2]).resolve(), Path(sys.argv[3])) for n in ("bach", "satie", "chords", "scale", *BOWED)]
        with ProcessPoolExecutor(4) as pool:
            list(pool.map(picture, jobs))
