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
BLUE, GREY, ORANGE, GREEN = "#257de0", "#9aa0a8", "#d9661f", "#2a8a57"
FONTS = {"en": ["DejaVu Sans"], "ja": ["Noto Sans CJK JP"]}
NAMES = {"clarinet": ("Clarinet", "クラリネット"), "soprano-saxophone": ("Soprano saxophone", "ソプラノサックス"),
         "contrabassoon": ("Contrabassoon", "コントラファゴット"), "bass-flute": ("Bass flute", "バスフルート")}
STEPS = (("before (I-093)", "前（I-093）"), ("same wind at\nevery strength", "弾く強さで\n風を変えない"), ("no slow drift", "ゆっくりした\nゆらぎをなくす"),
         ("valve opens\nin 20 ms", "弁が20ミリ秒で\n開く"), ("counted from\n0.4 s", "0.4秒から\n数える"))


def read(name):
    with (HERE / name).open() as file:
        return list(csv.DictReader(file))


def clean(axes, grid="both"):
    axes.grid(True, axis=grid, color=GRID, lw=.8)
    axes.set_axisbelow(True)
    axes.spines[["top", "right"]].set_visible(False)
    axes.spines[["left", "bottom"]].set_color("#b5b5b5")
    axes.tick_params(colors=SOFT, length=0, pad=6)


def bars(axes, own, say):
    x = np.array([int(r["key"]) for r in own])
    for shift, when, colour, label in ((-.2, "before", GREY, say("Before", "前")), (.2, "after", BLUE, say("This study", "今回"))):
        axes.bar(x + shift, [100 * int(r[f"fresh_wrong_{when}"]) / int(r["notes"]) for r in own], .4, color=colour, label=label)
    axes.set(ylim=(0, 104), yticks=(0, 50, 100), xlim=(x[0] - .8, x[-1] + .8))
    clean(axes, "y")


def organ(say):
    figure, axes = plt.subplots(figsize=(10, 4.4))
    bars(axes, [r for r in read("notes.csv") if r["instrument"] == "pipe-organ"], say)
    axes.set_ylabel(say("Wrong notes of each key (%)", "鍵ごとの、外れた音の割合（%）"))
    axes.set_xlabel(say("Key (MIDI number; 60 is middle C)", "鍵の番号（MIDI。60が真ん中のド）"))
    axes.legend(frameon=False, loc="upper center", ncols=2)
    return figure


def others(say):
    rows = read("notes.csv")
    figure, grid = plt.subplots(4, 1, figsize=(10, 11), sharey=True)
    for axes, name in zip(grid, NAMES):
        bars(axes, [r for r in rows if r["instrument"] == name], say)
        axes.set_title(say(*NAMES[name]), loc="left", fontsize=14)
    grid[0].legend(frameon=False, loc="upper right", bbox_to_anchor=(1, 1.32), ncols=2)
    grid[1].set_ylabel(say("Wrong notes of each key (%)", "鍵ごとの、外れた音の割合（%）"))
    grid[-1].set_xlabel(say("Key (MIDI number; 60 is middle C)", "鍵の番号（MIDI。60が真ん中のド）"))
    return figure


def steps(say):
    rows = read("steps.csv")
    share = lambda text: 100 * int(text.split("/")[0]) / int(text.split("/")[1])
    figure, axes = plt.subplots(figsize=(10, 5.2))
    for column, colour, mark, label in (("keys_36_47", ORANGE, "s", say("keys 36 to 47", "鍵36〜47")), ("keys_48_63", BLUE, "o", say("keys 48 to 63", "鍵48〜63")),
                                        ("keys_64_96", GREEN, "^", say("keys 64 to 96", "鍵64〜96")),
                                        ("keys_97_120", INK, "D", say("97 to 120, upper rows only", "97〜120（上の列の管だけ）"))):
        values = [share(r[column]) for r in rows]
        axes.plot(values, color=colour, lw=2, marker=mark, ms=8, label=label)
    axes.set_xticks(range(len(rows)), [say(*s) for s in STEPS])
    axes.set(ylim=(0, None))
    axes.set_ylabel(say("Wrong notes (%)", "外れた音の割合（%）"))
    clean(axes, "y")
    axes.tick_params(axis="x", colors=INK, labelsize=11.5)
    axes.legend(frameon=False)
    return figure


def drift(say):
    figure, axes = plt.subplots(figsize=(10, 4.2))
    for when, colour, label in (("before", GREY, say("Before: the drift of a player", "前：人の息のゆらぎ")), ("after", BLUE, say("This study: wind from a blower", "今回：送風機の風"))):
        own = [r for r in read("drift.csv") if r["program"] == when]
        axes.plot([float(r["time_s"]) for r in own], [float(r["cents"]) for r in own], color=colour, lw=2.4, label=label)
    axes.set_xlabel(say("Time since the key went down (s)", "鍵を押してからの時間（秒）"))
    axes.set_ylabel(say("Pitch, away from the key\n(cents)", "鍵の高さからのずれ\n（セント）"))
    axes.set(ylim=(-5, 5), xlim=(.4, 4))
    clean(axes)
    axes.legend(frameon=False, loc="upper right", ncols=2)
    return figure


def charts(out):
    for index, language in enumerate(("en", "ja")):
        plt.rcParams.update({"font.family": FONTS[language], "font.size": 13, "axes.unicode_minus": False, "text.color": INK, "axes.labelcolor": INK})
        for draw in (organ, steps, drift, others):
            figure = draw(lambda *words: words[index])
            figure.tight_layout()
            figure.savefig(out / f"{draw.__name__}.{language}.png", dpi=150, facecolor="white")
            plt.close(figure)


def spectrogram(path, to):
    """The energy of both channels is added. 0 dB is the loudest point of the picture."""
    data, size, hop = path.read_bytes(), 4096, 480
    x = np.frombuffer(data[data.index(b"data") + 8:], "<f4").reshape(-1, 2).astype(float)[:int(4.2 * RATE)]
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
        for version in ("old", "new"):
            spectrogram(Path(sys.argv[2]) / version / "organ.wav", Path(sys.argv[3]) / f"organ-{version}.webp")
