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
NAMES = {"electric-guitar": ("Electric guitar", "エレキギター"), "electric-bass": ("Electric bass", "エレキベース"),
         "clavinet": ("Clavinet", "クラヴィネット"), "clavichord": ("Clavichord", "クラヴィコード")}
SHOWN = tuple(NAMES)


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


def pulses(say):
    rows = read("pulses.csv")
    figure, all_axes = plt.subplots(2, 1, figsize=(10, 8))
    for axes, name, note in zip(all_axes, ("electric-guitar", "clavinet"), (
            say("Electric guitar, E3", "エレキギター、ミ3"), say("Clavinet, C4", "クラヴィネット、ド4"))):
        for force, colour, label in (("0.24", "#86b8f0", say("Soft", "弱く")), ("0.94", "#123e70", say("Loud", "強く"))):
            part = [r for r in rows if r["instrument"] == name and r["force"] == force]
            axes.plot(column(part, "time_ms"), column(part, "output"), color=colour, lw=2, label=label)
        axes.set_title(note, loc="left", fontsize=14)
        axes.margins(x=0)
        clean(axes)
        axes.set_ylabel(say("Output of the speaker", "スピーカーの出力"))
    all_axes[0].legend(frameon=False, ncol=2, loc="lower right", bbox_to_anchor=(1.0, 1.0))
    all_axes[1].set_xlabel(say("Time (ms), three periods, 0.1 s after the start", "時間（ms）。鳴り始めの0.1秒後から3周期"))
    return figure


def harmonics(say):
    rows = read("keys.csv")
    figure, grid = plt.subplots(2, 2, figsize=(11, 8), sharex=True, sharey=True)
    for axes, name in zip(grid.flat, NAMES):
        own = [r for r in rows if r["instrument"] == name]
        keys = sorted({int(r["key"]) for r in own})
        key = keys[len(keys) // 3]
        for k, (force, colour, label) in enumerate(zip(("0.24", "0.6", "0.94"), ("#a9cdf5", BLUE, "#123e70"),
                                                     (say("Soft", "弱く"), say("Medium", "中くらい"), say("Loud", "強く")))):
            row = next(r for r in own if r["key"] == str(key) and r["force"] == force)
            level = np.array([float(row[f"partial_{n}_db"]) for n in range(1, 13)]).clip(-60)
            axes.bar(np.arange(1, 13) + .27 * (k - 1), level + 60, .24, bottom=-60, color=colour, label=label)
        axes.set_title(say(*NAMES[name]) + say(f", key {key}", f"、鍵{key}"), loc="left", fontsize=14)
        axes.set(xticks=range(1, 13), ylim=(-60, 2))
        clean(axes, "y")
    grid[1, 1].legend(frameon=False, ncol=3, loc="upper right", bbox_to_anchor=(1.0, -.17))
    grid[1, 0].set_ylabel(say("Level against the strongest partial (dB)", "いちばん強い倍音に対する大きさ（dB）"))
    for axes in grid[1]:
        axes.set_xlabel(say("Partial", "倍音の番号"))
    return figure


def rows_of(say, rows, draw, label, title, log=False):
    figure, axes = plt.subplots(figsize=(9, 4.2))
    for y, row in enumerate(rows):
        draw(axes, y, row)
    axes.set_yticks(range(len(rows)), [say(*NAMES[r["instrument"]]) for r in rows], color=INK)
    axes.set(ylim=(len(rows) + .4, -.6), xlabel=label)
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


def scores(say):
    rows = sorted(read("scores.csv"), key=lambda r: float(r["old"]) - float(r["new"]))
    return rows_of(say, rows, lambda axes, y, r: pair(axes, y, [float(r["old"]), float(r["new"])], (GREY, BLUE),
                                                      ("I-077", say("This study", "今回"))),
                   say("Score for the instrument's own name (0 to 1)", "その楽器の名前に付いた点（0〜1）"),
                   say("The classifier scores some higher, some lower", "判定AIの点は、上がった楽器も下がった楽器もある"))


def charts(out):
    for name, draw in (("pulses", pulses), ("harmonics", harmonics), ("scores", scores)):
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
