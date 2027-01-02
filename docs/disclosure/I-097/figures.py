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
NAMES = {"clarinet": ("Clarinet", "クラリネット"), "eb-clarinet": ("E♭ clarinet", "E♭クラリネット"),
         "bass-clarinet": ("Bass clarinet", "バスクラリネット"), "contrabass-clarinet": ("Contrabass clarinet", "コントラバスクラリネット"),
         "soprano-saxophone": ("Soprano saxophone", "ソプラノサックス"), "alto-saxophone": ("Alto saxophone", "アルトサックス"),
         "tenor-saxophone": ("Tenor saxophone", "テナーサックス"), "baritone-saxophone": ("Baritone saxophone", "バリトンサックス"),
         "oboe": ("Oboe", "オーボエ"), "oboe-damore": ("Oboe d'amore", "オーボエ・ダモーレ"), "english-horn": ("Cor anglais", "コーラングレ"),
         "bassoon": ("Bassoon", "ファゴット"), "contrabassoon": ("Contrabassoon", "コントラファゴット"), "bass-flute": ("Bass flute", "バスフルート"),
         "recorder": ("Recorder", "リコーダー"), "shakuhachi": ("Shakuhachi", "尺八"), "shinobue": ("Shinobue", "篠笛"), "hichiriki": ("Hichiriki", "篳篥")}


def read(name):
    with (HERE / name).open() as file:
        return list(csv.DictReader(file))


def clean(axes, grid="both"):
    axes.grid(True, axis=grid, color=GRID, lw=.8)
    axes.set_axisbelow(True)
    axes.spines[["top", "right"]].set_visible(False)
    axes.spines[["left", "bottom"]].set_color("#b5b5b5")
    axes.tick_params(colors=SOFT, length=0, pad=6)


def instruments(say):
    """Share of wrong notes with noises that were not used to choose the blowing."""
    rows = [r for r in read("instruments.csv") if r["change"] != "as before"]
    share = lambda r, when: 100 * int(r[f"fresh_wrong_{when}"]) / int(r["notes"])
    rows.sort(key=lambda r: share(r, "before"))
    figure, axes = plt.subplots(figsize=(10, 8.6))
    place = np.arange(len(rows))
    for shift, when, colour, label in ((.2, "before", GREY, say("Before (I-093)", "前（I-093）")), (-.2, "after", BLUE, say("This study", "今回"))):
        values = np.array([share(r, when) for r in rows])
        axes.barh(place + shift, values, .36, color=colour, label=label)
        for y, v in zip(place + shift, values):
            axes.text(v, y, f" {v:.1f}", va="center", fontsize=11, color=SOFT)
    axes.set_yticks(place, [say(*NAMES[r["instrument"]]) for r in rows])
    axes.set_xlabel(say("Notes that end on a wrong pitch or break up (%)", "高さが外れる、または途切れる音の割合（%）"))
    clean(axes, "x")
    axes.tick_params(axis="y", colors=INK)
    axes.legend(frameon=False, loc="lower right")
    return figure


def keys(say):
    rows = read("notes.csv")
    figure, grid = plt.subplots(4, 1, figsize=(10, 11), sharey=True)
    for axes, name in zip(grid, ("alto-saxophone", "oboe", "bassoon", "contrabassoon")):
        own = [r for r in rows if r["instrument"] == name]
        x = np.array([int(r["key"]) for r in own])
        for shift, when, colour, label in ((-.2, "before", GREY, say("Before (I-093)", "前（I-093）")), (.2, "after", BLUE, say("This study", "今回"))):
            axes.bar(x + shift, [100 * int(r[f"fresh_wrong_{when}"]) / int(r["notes"]) for r in own], .4, color=colour, label=label)
        axes.set_title(say(*NAMES[name]), loc="left", fontsize=14)
        axes.set(ylim=(0, 100), yticks=(0, 50, 100), xlim=(x[0] - .8, x[-1] + .8))
        clean(axes, "y")
    grid[0].legend(frameon=False, loc="upper right", bbox_to_anchor=(1, 1.32), ncols=2)
    grid[1].set_ylabel(say("Wrong notes of each key (%)", "鍵ごとの、外れた音の割合（%）"))
    grid[-1].set_xlabel(say("Key (MIDI number; 60 is middle C)", "鍵の番号（MIDI。60が真ん中のド）"))
    return figure


def ramp(say):
    rows = read("ramp.csv")
    figure, axes = plt.subplots(figsize=(10, 5.4))
    steps = [r["periods"] for r in rows if r["instrument"] == rows[0]["instrument"]]
    for name, colour, mark in (("alto-saxophone", BLUE, "o"), ("bassoon", ORANGE, "s"), ("clarinet", GREEN, "^"), ("oboe", INK, "D")):
        own = [100 * int(r["wrong"]) / int(r["notes"]) for r in rows if r["instrument"] == name]
        axes.plot(range(len(steps) - 1), own[:-1], color=colour, lw=2, marker=mark, ms=8, label=say(*NAMES[name]))
        axes.plot([len(steps) - .6], own[-1:], color=colour, marker=mark, ms=8, ls="none")
    axes.axvline(len(steps) - 1.3, color=GRID, lw=1.5)
    axes.set_xticks([*range(len(steps) - 1), len(steps) - .6], [*steps[:-1], say("no noise\nat all", "雑音なし")])
    axes.set(ylim=(0, None))
    axes.set_xlabel(say("Periods over which the noise comes in", "雑音を入れ終えるまでの周期の数"))
    axes.set_ylabel(say("Wrong notes (%)", "外れた音の割合（%）"))
    clean(axes, "y")
    axes.legend(frameon=False, ncols=2)
    return figure


def resonances(say):
    rows = read("resonances.csv")
    figure, pair = plt.subplots(2, 1, figsize=(10, 7.2), sharex=True, sharey=True)
    hz = 440 * 2 ** ((73 - 69) / 12)
    for axes, when, title in zip(pair, ("before", "after"), (say("Before: no vent hole. A lower peak is the highest", "前：穴が抜け落ちていた。低い方の山が、いちばん高い"),
                                                             say("This study: with the vent hole, the peak of the key is the highest", "今回：穴がある。鍵の高さの山が、いちばん高い"))):
        own = [r for r in rows if r["program"] == when]
        axes.plot([float(r["frequency_hz"]) for r in own], [float(r["input_impedance"]) for r in own], color=GREY if when == "before" else BLUE, lw=2)
        axes.axvline(hz, color=ORANGE, lw=1.6, ls="--")
        axes.annotate(say(f"played note, {hz:.0f} Hz", f"鳴らす高さ {hz:.0f} Hz"), (hz, .93), xycoords=("data", "axes fraction"), xytext=(8, 0),
                      textcoords="offset points", color=SOFT, fontsize=12, va="center")
        axes.set_title(title, loc="left", fontsize=14)
        axes.set(xlim=(0, 1500), ylim=(0, 1.08 * max(float(r["input_impedance"]) for r in rows)))
        clean(axes)
    pair[1].set_xlabel(say("Frequency (Hz)", "周波数（Hz）"))
    figure.supylabel(say("Pressure for a given flow (1 = endless tube)", "流れに対する圧力の大きさ（無限に長い管が1）"), fontsize=13, x=.015)
    return figure


def charts(out):
    for index, language in enumerate(("en", "ja")):
        plt.rcParams.update({"font.family": FONTS[language], "font.size": 13, "axes.unicode_minus": False, "text.color": INK, "axes.labelcolor": INK})
        for draw in (instruments, keys, ramp, resonances):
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
        for name in ("bassoon", "alto-saxophone"):
            for version in ("old", "new"):
                spectrogram(Path(sys.argv[2]) / version / f"{name}.wav", Path(sys.argv[3]) / f"{name}-{version}.webp")
