"""Draw the chart and the spectrograms of this study.

usage: figures.py charts OUT | figures.py spectrograms PIECES OUT
PIECES is the folder written by "measure.py OLD PIECES". Needs NumPy, Matplotlib, Pillow and the ffmpeg command.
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
BLUE, GREY = "#257de0", "#9aa0a8"
FONTS = {"en": ["Geist", "DejaVu Sans"], "ja": ["Noto Sans CJK JP"]}
NAMES = {"acoustic-guitar": ("Steel-string guitar", "アコースティックギター"), "oud": ("Oud", "ウード"), "violin": ("Violin", "バイオリン"),
         "double-bass": ("Double bass", "コントラバス"), "handpan": ("Handpan", "ハンドパン"),
         "electric-piano": ("Electric piano", "エレクトリックピアノ"), "bass-drum": ("Kick drum", "キックドラム"),
         "snare-drum": ("Snare drum", "スネアドラム"), "floor-tom": ("Floor tom", "フロアタム"), "tom-tom": ("Tom-tom", "タムタム"),
         "taiko": ("Taiko", "和太鼓"), "crash-cymbal": ("Crash cymbal", "クラッシュシンバル"),
         "ride-cymbal": ("Ride cymbal", "ライドシンバル"), "tam-tam": ("Tam-tam", "銅鑼")}
SHOWN = ("bass-drum", "snare-drum", "taiko", "tam-tam")


def cost(say):
    with (HERE / "cost.csv").open() as file:
        rows = list(csv.DictReader(file))[::-1]
    figure, pair = plt.subplots(1, 2, figsize=(12, 8.4), sharey=True)
    place = np.arange(len(rows))
    for axes, kind, unit, title in ((pair[0], "start", "s", say("Time to start (s)", "準備にかかる時間（秒）")),
                                    (pair[1], "load", "percent", say("Load while playing (% of one core)", "演奏中の負荷（1コアに対する%）"))):
        for shift, when, colour, label in ((.2, "before", GREY, say("Study program", "試作")),
                                           (-.2, "after", BLUE, say("This study", "今回"))):
            values = np.array([float(r[f"{kind}_{when}_{unit}"]) for r in rows])
            axes.barh(place + shift, values, .36, color=colour, label=label)
            for y, v in zip(place + shift, values):
                axes.text(v, y, f" {v:.2f}" if unit == "s" else f" {v:.0f}", va="center", fontsize=10.5, color=SOFT)
        axes.set_title(title, loc="left", fontsize=14)
        axes.grid(True, axis="x", color=GRID, lw=.8)
        axes.set_axisbelow(True)
        axes.spines[["top", "right", "left"]].set_visible(False)
        axes.spines["bottom"].set_color("#b5b5b5")
        axes.tick_params(colors=SOFT, length=0, pad=6)
        axes.margins(x=.12)
    pair[0].set_yticks(place, [say(*NAMES[r["instrument"]]) for r in rows], color=INK)
    pair[1].legend(frameon=False, loc="lower right")
    return figure


def charts(out):
    for index, language in enumerate(("en", "ja")):
        plt.rcParams.update({"font.family": FONTS[language], "font.size": 13, "axes.unicode_minus": False, "text.color": INK,
                             "axes.labelcolor": INK})
        figure = cost(lambda *words: words[index])
        figure.tight_layout()
        figure.savefig(out / f"cost.{language}.png", dpi=150, facecolor="white")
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
