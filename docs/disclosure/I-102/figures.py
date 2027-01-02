"""Draw the charts of this study from levels.csv. usage: figures.py OUT. Needs NumPy and Matplotlib."""
import csv
import re
import sys
from pathlib import Path

import matplotlib
import numpy as np

matplotlib.use("Agg")
import matplotlib.pyplot as plt

HERE = Path(__file__).resolve().parent
INK, SOFT, GRID = "#191919", "#666666", "#e4e4e4"
BLUE, GREY = "#257de0", "#9aa0a8"
FONTS = {"en": ["DejaVu Sans"], "ja": ["Noto Sans CJK JP"]}
BUILDS = (("before", GREY, "o", "Before", "前"), ("after", BLUE, "D", "After", "今回"))
SHOWN = {"cello": ("Cello", "チェロ"), "viola": ("Viola", "ビオラ"), "classical-guitar": ("Classical guitar", "クラシックギター"), "accordion": ("Accordion", "アコーディオン")}


def read():
    table = {}
    with (HERE / "levels.csv").open() as file:
        for r in csv.DictReader(file):
            table.setdefault(r["instrument"], []).append([int(r["key"]), float(r["level_db_before"]), float(r["level_db_after"])])
    return {n: np.array(v) for n, v in table.items()}


def largest(levels):
    return np.abs(np.diff(levels[:, 1:], axis=0)).max(0)


def clean(axes, grid):
    axes.grid(True, axis=grid, color=GRID, lw=.8)
    axes.set_axisbelow(True)
    axes.spines[["top", "right"]].set_visible(False)
    axes.spines[["left", "bottom"]].set_color("#b5b5b5")
    axes.tick_params(colors=SOFT, length=0, pad=6)


def keys(table, say):
    """The level of every key of four instruments."""
    figure, grid = plt.subplots(2, 2, figsize=(11, 7), sharey=True)
    for axes, name in zip(grid.flat, SHOWN):
        own = table[name]
        for i, (_, colour, mark, *words) in enumerate(BUILDS, 1):
            axes.plot(own[:, 0], own[:, i] - own[:, i].mean(), color=colour, marker=mark, ms=4.5, lw=1.3, label=say(*words))
        axes.set_title(say(*SHOWN[name]), loc="left", fontsize=14)
        clean(axes, "both")
        axes.tick_params(labelleft=True)
    figure.legend(*grid[0, 0].get_legend_handles_labels(), frameon=False, loc="upper right", ncols=2)
    figure.supxlabel(say("Key (60 = middle C)", "鍵の番号（60が中央のド）"))
    figure.supylabel(say("Loudness against the mean of all keys (dB)", "全部の鍵の平均と比べた音量（dB）"))
    return figure


def steps(table, say):
    """The largest step between neighbouring keys, for the instruments in which it changed by 0.5 dB or more."""
    own = {n: largest(v) for n, v in table.items()}
    order = sorted((n for n, (a, b) in own.items() if abs(a - b) >= .5), key=lambda n: own[n][0])
    figure, axes = plt.subplots(figsize=(9.5, 1.4 + .32 * len(order)))
    for i, n in enumerate(order):
        axes.plot(own[n], [i, i], color=GRID, lw=3, zorder=1)
    for i, (_, colour, mark, *words) in enumerate(BUILDS):
        axes.scatter([own[n][i] for n in order], range(len(order)), color=colour, marker=mark, s=42, label=say(*words), zorder=2)
    japanese = dict(re.findall(r"^\| \[[^/\]]+ / ([^\]]+)\]\(([^/]+)/", (HERE / "../../../instruments/README.md").read_text(), re.M))
    names = {} if say("en", "ja") == "en" else {folder: name for name, folder in japanese.items()}
    axes.set_yticks(range(len(order)), [names.get(n, n.replace("-", " ").capitalize()) for n in order])
    axes.set(xlim=(0, None), ylim=(-.7, len(order) - .3))
    axes.set_xlabel(say("Largest step in loudness between two neighbouring keys (dB)", "隣り合う鍵の音量の差のうち、最大のもの（dB）"))
    axes.legend(frameon=False, loc="lower right", fontsize=13)
    clean(axes, "x")
    axes.tick_params(axis="y", colors=INK, labelsize=12)
    return figure


if __name__ == "__main__":
    table = read()
    for index, language in enumerate(("en", "ja")):
        plt.rcParams.update({"font.family": FONTS[language], "font.size": 13, "axes.unicode_minus": False, "text.color": INK, "axes.labelcolor": INK})
        for draw in (keys, steps):
            figure = draw(table, lambda *words: words[index])
            figure.tight_layout(rect=(0, 0, 1, .95) if draw is keys else None)
            figure.savefig(Path(sys.argv[1]) / f"{draw.__name__}.{language}.png", dpi=150, facecolor="white")
            plt.close(figure)
