"""Draw the charts and spectrograms of this study.

usage: figures.py charts OUT | figures.py spectrograms PIECES OUT
PIECES is the folder written by "measure.py pieces". Needs NumPy, Matplotlib, Pillow and the ffmpeg command.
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

HERE = Path(__file__).resolve().parent
RATE = 48_000
INK, SOFT, GRID = "#191919", "#666666", "#e4e4e4"
BLUE, ORANGE, GREY = "#257de0", "#f47230", "#9aa0a8"
FONTS = {"en": ["Geist", "DejaVu Sans"], "ja": ["Noto Sans CJK JP"]}
NAMES = {
    "bass-drum": ("Bass drum", "バスドラム"), "orchestral-bass-drum": ("Orchestral bass drum", "大太鼓"), "floor-tom": ("Floor tom", "フロアタム"),
    "tom-tom": ("Tom-tom", "タムタム"), "rototom": ("Rototom", "ロートタム"), "snare-drum": ("Snare drum", "スネアドラム"), "taiko": ("Taiko", "和太鼓"),
    "timpani": ("Timpani", "ティンパニ"), "bongos": ("Bongos", "ボンゴ"), "conga": ("Conga", "コンガ"), "djembe": ("Djembe", "ジャンベ"),
    "frame-drum": ("Frame drum", "フレームドラム"), "tabla": ("Tabla", "タブラ"), "talking-drum": ("Talking drum", "トーキングドラム"),
    "tsuzumi": ("Tsuzumi", "鼓"), "tambourine": ("Tambourine", "タンバリン"), "marimba": ("Marimba", "マリンバ"), "xylophone": ("Xylophone", "シロフォン"),
    "vibraphone": ("Vibraphone", "ヴィブラフォン"), "glockenspiel": ("Glockenspiel", "グロッケンシュピール"), "celesta": ("Celesta", "チェレスタ"),
    "tubular-bells": ("Tubular bells", "チューブラーベル"), "triangle": ("Triangle", "トライアングル"), "crash-cymbal": ("Crash cymbal", "クラッシュシンバル"),
    "ride-cymbal": ("Ride cymbal", "ライドシンバル"), "hi-hat": ("Hi-hat", "ハイハット"), "cymbals": ("Clash cymbals", "合わせシンバル"),
    "tam-tam": ("Tam-tam", "銅鑼"), "steelpan": ("Steelpan", "スチールパン"), "handpan": ("Handpan", "ハンドパン"), "wood-block": ("Wood block", "ウッドブロック"),
    "castanets": ("Castanets", "カスタネット"), "electric-piano": ("Electric piano", "エレクトリックピアノ")}
SHOWN = ("timpani", "snare-drum", "tom-tom", "djembe", "marimba", "vibraphone", "crash-cymbal", "tam-tam", "tambourine", "electric-piano")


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


def contact(say):
    rows = read("contact.csv")
    figure, both = plt.subplots(1, 2, figsize=(11, 4.8), sharex=True, sharey=True)
    for axes, version, colour, name in zip(both, ("first", "final"), (GREY, BLUE), (
            say("First version: the force chatters", "最初のやり方：力が細かく震える"), say("This study: one smooth push", "今回：なめらかに1回押す"))):
        part = [r for r in rows if r["version"] == version]
        axes.plot(1000 * column(part, "time_s"), column(part, "force_n"), color=colour, lw=1.6)
        axes.set_title(name, fontsize=14)
        axes.set(xlim=(0, 5), xlabel=say("Time since first contact (ms)", "触れてからの時間（ミリ秒）"))
        clean(axes)
    both[0].set_ylabel(say("Force of the stick on the skin (N)", "ばちが皮を押す力（N）"))
    return figure


def rows_of(say, rows, draw, label, title, log=False):
    figure, axes = plt.subplots(figsize=(9, 11))
    for y, row in enumerate(rows):
        draw(axes, y, row)
    axes.set_yticks(range(len(rows)), [say(*NAMES[r["instrument"]]) for r in rows], color=INK)
    axes.set(ylim=(len(rows) + 1.2, -.6), xlabel=label)
    if log:
        axes.set_xscale("log")
    axes.set_title(title)
    axes.legend(frameon=False, loc="lower center", ncol=3)
    clean(axes, "x")
    return figure


def pair(axes, y, values, colours, labels):
    axes.plot([min(values), max(values)], [y, y], color="#c7cbd1", lw=3, solid_capstyle="round", zorder=1)
    for value, colour, label in zip(values, colours, labels):
        axes.plot(value, y, "o", color=colour, ms=8, mec="white", label=label if y == 0 else None)


def bright(say):
    labels = say("Soft", "弱く"), say("Medium", "中くらい"), say("Loud", "強く")
    figure = rows_of(say, read("instruments.csv"), lambda axes, y, r: pair(
        axes, y, [float(r[f"spectral_centre_{s}_hz"]) for s in ("soft", "medium", "loud")], ("#a9cdf5", BLUE, "#123e70"), labels),
        say("Centre of the spectrum, mean of all keys (Hz)", "音の重心、全部の鍵の平均（Hz）"),
        say("A harder blow makes most instruments brighter", "強く叩くと、多くの楽器で音が明るくなる"), True)
    figure.axes[0].set_xticks([100, 200, 500, 1000, 2000, 5000, 10000], ["100", "200", "500", "1000", "2000", "5000", "10000"])
    figure.axes[0].set_xticks([], minor=True)
    return figure


def scores(say):
    rows = sorted(read("scores.csv"), key=lambda r: float(r["old"]) - float(r["new"]))
    return rows_of(say, rows, lambda axes, y, r: pair(axes, y, [float(r["old"]), float(r["new"])], (GREY, BLUE),
                                                      ("I-077", say("This study", "今回"))),
                   say("Score for the instrument's own name (0 to 1)", "その楽器の名前に付いた点（0〜1）"),
                   say("The classifier scores some higher, some lower", "判定AIの点は、上がった楽器も下がった楽器もある"))


def charts(out):
    for name, draw in (("contact", contact), ("bright", bright), ("scores", scores)):
        for language in ("en", "ja"):
            with plt.rc_context({"font.family": FONTS[language], "font.size": 13, "axes.titlesize": 16, "axes.titleweight": "bold",
                                 "axes.titlepad": 14, "text.color": INK, "axes.labelcolor": INK, "axes.labelpad": 8}):
                figure = draw((lambda en, ja: en) if language == "en" else (lambda en, ja: ja))
                figure.tight_layout()
                figure.savefig(out / f"{name}.{language}.png", dpi=150, facecolor="white")
                plt.close(figure)


def loudness(path):
    log = subprocess.run(["ffmpeg", "-hide_banner", "-i", path, "-af", "ebur128", "-f", "null", "-"], capture_output=True,
                         text=True, check=True).stderr
    return float(re.findall(r"I:\s+(-?[\d.]+) LUFS", log)[-1])


def picture(job):
    """One piece with the old and the new model at equal loudness. The energy of both channels is added."""
    name, pieces, out = job
    size, hop, powers = 2048, 480, []
    for version in ("old", "new"):
        path = pieces / version / f"{name}.wav"
        data = path.read_bytes()
        x = np.frombuffer(data[data.index(b"data") + 8:], "<f4").reshape(-1, 2).astype(float)[:8 * RATE]
        x = np.pad(x, ((size // 2, size // 2), (0, 0))) * 10 ** (-loudness(path) / 20)
        window = np.hanning(size)[:, None]
        powers.append(np.array([(np.abs(np.fft.rfft(x[i:i + size] * window, axis=0)) ** 2).sum(1)
                                for i in range(0, len(x) - size, hop)]).T)
    top = max(p.max() for p in powers)
    for version, power in zip(("old", "new"), powers):
        level = 10 * np.log10(power / top + 1e-12)[:int(12000 * size / RATE) + 1]
        figure = plt.figure(figsize=(7.6, 3.4), dpi=140, facecolor="#101014")
        axes = figure.add_axes([.1, .18, .79, .77])
        image = axes.imshow(level, origin="lower", aspect="auto", vmin=-80, vmax=0, cmap="magma", interpolation="bilinear",
                            extent=[0, level.shape[1] * hop / RATE, 0, 12])
        axes.set(yticks=[0, 3, 6, 9, 12])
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
        Image.fromarray(np.asarray(figure.canvas.buffer_rgba())[..., :3]).save(out / f"{name}-{version}.webp", quality=82, method=6)
        plt.close(figure)


if __name__ == "__main__":
    if sys.argv[1] == "charts":
        charts(Path(sys.argv[2]))
    else:
        with ProcessPoolExecutor(4) as pool:
            list(pool.map(picture, [(n, Path(sys.argv[2]), Path(sys.argv[3])) for n in SHOWN]))
