"""Draw the charts and the spectrograms of this study.

usage: figures.py charts OUT | figures.py spectrograms PIECES OUT
PIECES is the folder written by "measure.py pieces". Needs NumPy, Matplotlib and Pillow.
"""
import csv
import sys
from pathlib import Path

import matplotlib
import numpy as np
from PIL import Image

matplotlib.use("Agg")
import matplotlib.pyplot as plt

HERE = Path(__file__).resolve().parent
RATE = 48_000
INK, SOFT, GRID = "#191919", "#666666", "#e4e4e4"
BLUE, GREY = "#257de0", "#9aa0a8"
FONTS = {"en": ["DejaVu Sans"], "ja": ["Noto Sans CJK JP"]}
NAMES = {
    "clarinet": ("Clarinet", "クラリネット"), "eb-clarinet": ("E♭ clarinet", "E♭クラリネット"),
    "contrabass-clarinet": ("Contrabass clarinet", "コントラバスクラリネット"), "soprano-saxophone": ("Soprano saxophone", "ソプラノサックス"),
    "alto-saxophone": ("Alto saxophone", "アルトサックス"), "tenor-saxophone": ("Tenor saxophone", "テナーサックス"),
    "baritone-saxophone": ("Baritone saxophone", "バリトンサックス"),
}
BUILDS = (("before", GREY, "o", "Before (I-099)", "前（I-099）"), ("after", BLUE, "D", "After", "今回"))
TOUCHES = (("breath", "Breath only", "息だけ"), ("soft", "Soft tongue", "やわらかい舌"), ("hard", "Hard tongue", "はっきりした舌"))


def read(name):
    with (HERE / name).open() as file:
        return list(csv.DictReader(file))


def clean(axes, grid="both"):
    axes.grid(True, axis=grid, color=GRID, lw=.8)
    axes.set_axisbelow(True)
    axes.spines[["top", "right"]].set_visible(False)
    axes.spines[["left", "bottom"]].set_color("#b5b5b5")
    axes.tick_params(colors=SOFT, length=0, pad=6)


def rise(say):
    """Every key of the seven instruments."""
    rows = read("keys.csv")
    top = 1.05 * max(float(r[f"rise_ms_hard_{build[0]}"] or 0) for r in rows for build in BUILDS)
    figure, grid = plt.subplots(4, 2, figsize=(11, 12.5), sharey=True)
    for axes, name in zip(grid.flat, NAMES):
        own = [r for r in rows if r["instrument"] == name]
        keys = [int(r["key"]) for r in own]
        for build, colour, mark, *words in BUILDS:
            axes.plot(keys, [float(r[f"rise_ms_hard_{build}"] or "nan") for r in own], color=colour, marker=mark, ms=4.5, lw=1.3, label=say(*words))
        axes.set_title(say(*NAMES[name]), loc="left", fontsize=14)
        axes.set(ylim=(0, top), xlim=(keys[0] - 1, keys[-1] + 1))
        clean(axes)
        axes.tick_params(labelleft=True)
    grid[3, 1].axis("off")
    grid[3, 1].legend(*grid[0, 0].get_legend_handles_labels(), frameon=False, loc="center", fontsize=14)
    figure.supxlabel(say("Key (60 = middle C)", "鍵の番号（60が中央のド）"))
    figure.supylabel(say("Time to half the level, hard tongue (ms)", "大きさが半分に届くまでの時間（はっきりした舌、ミリ秒）"))
    return figure


def wrong(say):
    rows = read("instruments.csv")
    place = np.arange(len(rows))[::-1]
    figure, grid = plt.subplots(1, 3, figsize=(12, 5.2), sharey=True, sharex=True)
    for axes, (touch, *title) in zip(grid, TOUCHES):
        for i, (build, colour, _, *words) in enumerate(BUILDS):
            share = [100 * int(r[f"wrong_{touch}_{build}"]) / int(r["notes"]) for r in rows]
            bars = axes.barh(place + .2 - .4 * i, share, .36, color=colour, label=say(*words))
            axes.bar_label(bars, [f"{s:.1f}" for s in share], padding=4, fontsize=10.5, color=INK)
        axes.set_title(say(*title), loc="left", fontsize=14)
        clean(axes, "x")
        axes.margins(x=.16)
    grid[0].set_yticks(place, [say(*NAMES[r["instrument"]]) for r in rows])
    grid[0].tick_params(axis="y", colors=INK, labelsize=12.5)
    grid[1].set_xlabel(say("Wrong notes (%)", "外れた音の割合（%）"))
    figure.legend(*grid[0].get_legend_handles_labels(), frameon=False, loc="upper right", ncols=2)
    return figure


def wave(say):
    rows = read("wave.csv")
    figure, grid = plt.subplots(2, 1, figsize=(10, 5), sharex=True, sharey=True)
    for axes, (build, colour, _, *words) in zip(grid, BUILDS):
        own = [r for r in rows if r["build"] == build]
        x = [float(r["time_ms"]) for r in own]
        axes.fill_between(x, [float(r["low"]) for r in own], [float(r["high"]) for r in own], color=colour, lw=.5)
        axes.axvline(0, color=INK, lw=1, ls=(0, (4, 3)))
        axes.set_title(say(*words), loc="left", fontsize=14)
        axes.set(ylim=(-1.05, 1.05), yticks=(-1, 0, 1), xlim=(x[0], x[-1]))
        clean(axes)
    figure.supylabel(say("Sound pressure (loudest = 1)", "音の圧力（最大を1とする）"))
    grid[-1].set_xlabel(say("Time from the note-on (ms)", "音を弾いてからの時間（ミリ秒）"))
    return figure


def charts(out):
    for index, language in enumerate(("en", "ja")):
        plt.rcParams.update({"font.family": FONTS[language], "font.size": 13, "axes.unicode_minus": False, "text.color": INK, "axes.labelcolor": INK})
        for draw in (rise, wrong, wave):
            figure = draw(lambda *words: words[index])
            figure.tight_layout(rect=(0, 0, 1, .94) if draw is wrong else None)
            figure.savefig(out / f"{draw.__name__}.{language}.png", dpi=150, facecolor="white")
            plt.close(figure)


def spectrogram(path, to):
    """The energy of both channels is added. 0 dB is the loudest point of the picture."""
    data, size, hop = path.read_bytes(), 2048, 240
    x = np.frombuffer(data[data.index(b"data") + 8:], "<f4").reshape(-1, 2).astype(float)[:int(2.8 * RATE)]
    x, window = np.pad(x, ((size // 2, size // 2), (0, 0))), np.hanning(size)[:, None]
    power = np.array([(np.abs(np.fft.rfft(x[i:i + size] * window, axis=0)) ** 2).sum(1) for i in range(0, len(x) - size, hop)]).T
    level = 10 * np.log10(power / power.max() + 1e-12)[:int(4000 * size / RATE) + 1]
    figure = plt.figure(figsize=(7.6, 3.6), dpi=140, facecolor="#101014")
    axes = figure.add_axes([.1, .18, .79, .77])
    image = axes.imshow(level, origin="lower", aspect="auto", vmin=-60, vmax=0, cmap="magma", interpolation="bilinear",
                        extent=[0, level.shape[1] * hop / RATE, 0, 4])
    axes.set(yticks=[0, 1, 2, 3, 4])
    axes.set_xlabel("Time (s)", color="#d6d9de", fontsize=13)
    axes.set_ylabel("Frequency (kHz)", color="#d6d9de", fontsize=13)
    scale = figure.colorbar(image, cax=figure.add_axes([.905, .18, .018, .77]), ticks=[0, -20, -40, -60])
    scale.ax.set_yticklabels(["0 dB", "−20", "−40", "−60"])
    for a in (axes, scale.ax):
        a.tick_params(colors="#d6d9de", labelsize=12, length=0)
    scale.outline.set_visible(False)
    for spine in axes.spines.values():
        spine.set_visible(False)
    figure.canvas.draw()
    Image.fromarray(np.asarray(figure.canvas.buffer_rgba())[..., :3]).save(to, quality=82, method=6)
    plt.close(figure)


if __name__ == "__main__":
    plt.rcParams["font.family"] = FONTS["en"]
    if sys.argv[1] == "charts":
        charts(Path(sys.argv[2]))
    else:
        for build in ("before", "after"):
            spectrogram(Path(sys.argv[2]) / build / "alto-saxophone.wav", Path(sys.argv[3]) / f"{build}.webp")
