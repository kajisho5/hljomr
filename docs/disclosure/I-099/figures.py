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
NAMES = {
    "clarinet": ("Clarinet", "クラリネット"), "eb-clarinet": ("E♭ clarinet", "E♭クラリネット"), "bass-clarinet": ("Bass clarinet", "バスクラリネット"),
    "contrabass-clarinet": ("Contrabass clarinet", "コントラバスクラリネット"), "soprano-saxophone": ("Soprano saxophone", "ソプラノサックス"),
    "alto-saxophone": ("Alto saxophone", "アルトサックス"), "tenor-saxophone": ("Tenor saxophone", "テナーサックス"),
    "baritone-saxophone": ("Baritone saxophone", "バリトンサックス"), "oboe": ("Oboe", "オーボエ"), "oboe-damore": ("Oboe d’amore", "オーボエ・ダモーレ"),
    "english-horn": ("English horn", "イングリッシュホルン"), "bassoon": ("Bassoon", "ファゴット"), "contrabassoon": ("Contrabassoon", "コントラファゴット"),
    "hichiriki": ("Hichiriki", "篳篥"), "piccolo": ("Piccolo", "ピッコロ"), "flute": ("Flute", "フルート"), "alto-flute": ("Alto flute", "アルトフルート"),
    "bass-flute": ("Bass flute", "バスフルート"), "recorder": ("Recorder", "リコーダー"), "shakuhachi": ("Shakuhachi", "尺八"), "shinobue": ("Shinobue", "篠笛"),
    "trumpet": ("Trumpet", "トランペット"), "piccolo-trumpet": ("Piccolo trumpet", "ピッコロトランペット"), "cornet": ("Cornet", "コルネット"),
    "flugelhorn": ("Flugelhorn", "フリューゲルホルン"), "horn": ("Horn", "ホルン"), "alto-trombone": ("Alto trombone", "アルトトロンボーン"),
    "trombone": ("Trombone", "トロンボーン"), "bass-trombone": ("Bass trombone", "バストロンボーン"), "baritone-horn": ("Baritone horn", "バリトンホルン"),
    "euphonium": ("Euphonium", "ユーフォニアム"), "wagner-tuba": ("Wagner tuba", "ワーグナーチューバ"), "tuba": ("Tuba", "チューバ"), "sousaphone": ("Sousaphone", "スーザフォン"),
}
TOUCHES = (("breath", GREY, "o", "Breath only", "息だけ"), ("soft", ORANGE, "s", "Soft tongue", "やわらかい舌"), ("hard", BLUE, "D", "Hard tongue", "はっきりした舌"))


def read(name):
    with (HERE / name).open() as file:
        return list(csv.DictReader(file))


def clean(axes, grid="both"):
    axes.grid(True, axis=grid, color=GRID, lw=.8)
    axes.set_axisbelow(True)
    axes.spines[["top", "right"]].set_visible(False)
    axes.spines[["left", "bottom"]].set_color("#b5b5b5")
    axes.tick_params(colors=SOFT, length=0, pad=6)


def dots(column, rows, axes, say):
    """One row for each instrument, one mark for each touch."""
    place = np.arange(len(rows))[::-1]
    values = np.array([[float(r[column + t[0]]) for t in TOUCHES] for r in rows])
    axes.hlines(place, values.min(1), values.max(1), color=GRID, lw=3)
    for i, (_, colour, mark, *words) in enumerate(TOUCHES):
        axes.scatter(values[:, i], place, color=colour, marker=mark, s=52, label=say(*words), zorder=3)
    axes.set_yticks(place, [say(*NAMES[r["instrument"]]) for r in rows])
    axes.set(ylim=(-.8, len(rows) - .2), xlim=(0, None))
    clean(axes, "x")
    axes.tick_params(axis="y", colors=INK, labelsize=11.5)
    axes.legend(frameon=False, loc="lower center", bbox_to_anchor=(.45, 1), ncols=3)


def rise(say):
    figure, axes = plt.subplots(figsize=(10, 11))
    dots("rise_ms_", read("touches.csv"), axes, say)
    axes.set_xlabel(say("Time until the sound reaches half its level (ms)", "大きさが半分に届くまでの時間（ミリ秒）"))
    return figure


def wrong(say):
    rows = [{**r, **{f"share_{t[0]}": 100 * int(r[f"wrong_{t[0]}"]) / int(r["notes"]) for t in TOUCHES}} for r in read("touches.csv")]
    figure, axes = plt.subplots(figsize=(10, 11))
    dots("share_", rows, axes, say)
    axes.set_xlabel(say("Wrong notes (%)", "外れた音の割合（%）"))
    return figure


def wave(say):
    rows = read("wave.csv")
    figure, grid = plt.subplots(3, 1, figsize=(10, 7), sharex=True, sharey=True)
    for axes, (touch, colour, _, *words) in zip(grid, TOUCHES):
        own = [r for r in rows if r["touch"] == touch]
        x = [1000 * float(r["time_s"]) - 500 for r in own]
        axes.fill_between(x, [float(r["low"]) for r in own], [float(r["high"]) for r in own], color=colour, lw=.5)
        axes.axvline(0, color=INK, lw=1, ls=(0, (4, 3)))
        axes.set_title(say(*words), loc="left", fontsize=14)
        axes.set(ylim=(-1.05, 1.05), yticks=(-1, 0, 1), xlim=(x[0], x[-1]))
        clean(axes)
    grid[1].set_ylabel(say("Sound pressure, loudest point = 1", "音の圧力（いちばん大きい所を1とする）"))
    grid[-1].set_xlabel(say("Time from the second note-on (ms)", "2つ目の音を弾いてからの時間（ミリ秒）"))
    return figure


def floor(say):
    rows = [r for r in read("floor.csv") if r["touch"] == "hard"]
    figure, axes = plt.subplots(figsize=(10, 4.8))
    for name, colour, mark in (("contrabassoon", ORANGE, "s"), ("bassoon", BLUE, "o"), ("contrabass-clarinet", GREEN, "^"), ("tuba", INK, "D")):
        own = [r for r in rows if r["instrument"] == name]
        axes.plot([100 * int(r["wrong"]) / int(r["notes"]) for r in own], color=colour, lw=2, marker=mark, ms=8, label=say(*NAMES[name]))
    axes.set_xticks(range(4), [say("3 ms for\nevery note", "どの音も\n3ミリ秒"), say("at least\nhalf a period", "半周期\n以上"), say("at least\none period", "1周期\n以上"), say("at least\n1.5 periods", "1.5周期\n以上")])
    axes.set(ylim=(0, None))
    axes.set_ylabel(say("Wrong notes up to key 56 (%)", "鍵56までの、外れた音の割合（%）"))
    clean(axes, "y")
    axes.tick_params(axis="x", colors=INK)
    axes.legend(frameon=False)
    return figure


def charts(out):
    for index, language in enumerate(("en", "ja")):
        plt.rcParams.update({"font.family": FONTS[language], "font.size": 13, "axes.unicode_minus": False, "text.color": INK, "axes.labelcolor": INK})
        for draw in (rise, wave, floor, wrong):
            figure = draw(lambda *words: words[index])
            figure.tight_layout()
            figure.savefig(out / f"{draw.__name__}.{language}.png", dpi=150, facecolor="white")
            plt.close(figure)


def spectrogram(path, to):
    """The energy of both channels is added. 0 dB is the loudest point of the picture."""
    data, size, hop = path.read_bytes(), 2048, 240
    x = np.frombuffer(data[data.index(b"data") + 8:], "<f4").reshape(-1, 2).astype(float)[:int(3.7 * RATE)]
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
        for touch in ("breath", "hard"):
            spectrogram(Path(sys.argv[2]) / touch / "alto-saxophone.wav", Path(sys.argv[3]) / f"{touch}.webp")
