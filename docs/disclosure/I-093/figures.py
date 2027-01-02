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
    "clarinet": ("Clarinet", "クラリネット"), "eb-clarinet": ("E-flat clarinet", "小クラリネット（E♭）"),
    "bass-clarinet": ("Bass clarinet", "バスクラリネット"), "contrabass-clarinet": ("Contrabass clarinet", "コントラバスクラリネット"),
    "soprano-saxophone": ("Soprano saxophone", "ソプラノサックス"), "alto-saxophone": ("Alto saxophone", "アルトサックス"),
    "tenor-saxophone": ("Tenor saxophone", "テナーサックス"), "baritone-saxophone": ("Baritone saxophone", "バリトンサックス"),
    "oboe": ("Oboe", "オーボエ"), "oboe-damore": ("Oboe d’amore", "オーボエ・ダモーレ"),
    "english-horn": ("English horn", "イングリッシュホルン"), "bassoon": ("Bassoon", "ファゴット"),
    "contrabassoon": ("Contrabassoon", "コントラファゴット"), "hichiriki": ("Hichiriki", "篳篥"), "flute": ("Flute", "フルート"),
    "piccolo": ("Piccolo", "ピッコロ"), "alto-flute": ("Alto flute", "アルトフルート"), "bass-flute": ("Bass flute", "バスフルート"),
    "recorder": ("Recorder", "リコーダー"), "shakuhachi": ("Shakuhachi", "尺八"), "shinobue": ("Shinobue", "篠笛"),
    "pipe-organ": ("Pipe organ", "パイプオルガン"), "trumpet": ("Trumpet", "トランペット"), "cornet": ("Cornet", "コルネット"),
    "flugelhorn": ("Flugelhorn", "フリューゲルホルン"), "piccolo-trumpet": ("Piccolo trumpet", "ピッコロトランペット"),
    "alto-trombone": ("Alto trombone", "アルトトロンボーン"), "trombone": ("Tenor trombone", "トロンボーン"),
    "bass-trombone": ("Bass trombone", "バストロンボーン"), "horn": ("French horn", "ホルン"),
    "wagner-tuba": ("Wagner tuba", "ワーグナーチューバ"), "baritone-horn": ("Baritone horn", "バリトンホーン"),
    "euphonium": ("Euphonium", "ユーフォニアム"), "tuba": ("Tuba", "チューバ"), "sousaphone": ("Sousaphone", "スーザフォン"),
    "accordion": ("Accordion", "アコーディオン"), "bandoneon": ("Bandoneon", "バンドネオン"), "harmonica": ("Harmonica", "ハーモニカ"),
    "melodica": ("Melodica", "鍵盤ハーモニカ"), "reed-organ": ("Reed organ", "リードオルガン"), "sho": ("Shō", "笙")}
SHOWN = ("clarinet", "flute", "oboe", "alto-saxophone", "trumpet", "horn", "trombone", "shakuhachi", "harmonica", "pipe-organ")
OLD_NEW = {"old": "I-077", "new": "this study"}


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


def tubes(say):
    rows = read("tubes.csv")
    figure, all_axes = plt.subplots(3, 1, figsize=(10, 10.5), sharex=True)
    for axes, name, note in zip(all_axes, ("clarinet", "alto-saxophone", "trumpet"), (
            say("Clarinet, D3: peaks near 1 : 3 : 5", "クラリネット、レ3：山がおよそ1：3：5に並ぶ"),
            say("Alto saxophone, D♭3: peaks near 1 : 2 : 3", "アルトサックス、レ♭3：山がおよそ1：2：3に並ぶ"),
            say("Trumpet, B♭3: plays on the second peak", "トランペット、シ♭3：2番目の山で鳴る"))):
        part = [r for r in rows if r["instrument"] == name]
        hz = float(part[0]["key_hz"])
        axes.plot(column(part, "frequency_hz"), column(part, "input_impedance"), color=BLUE, lw=1.8)
        axes.axvline(hz, color=ORANGE, lw=1.6, ls="--")
        axes.annotate(say(f"played note, {hz:.0f} Hz", f"鳴らす高さ {hz:.0f} Hz"), (hz, .93), xycoords=("data", "axes fraction"), xytext=(8, 0),
                      textcoords="offset points", color=SOFT, fontsize=12, va="center")
        axes.set_title(note, loc="left", fontsize=14)
        axes.set(xlim=(0, 2500), ylim=(0, None))
        clean(axes)
    all_axes[1].set_ylabel(say("Pressure for a given flow at the mouthpiece\n(1 = endless tube of the same width)", "歌口での、流れに対する圧力の大きさ\n（同じ太さの無限に長い管を1とする）"))
    all_axes[2].set_xlabel(say("Frequency (Hz)", "周波数（Hz）"))
    return figure


def harmonics(say):
    rows = read("keys.csv")
    figure, grid = plt.subplots(3, 2, figsize=(11, 11.5), sharex=True, sharey=True)
    for axes, name in zip(grid.flat, ("clarinet", "flute", "oboe", "alto-saxophone", "trumpet", "harmonica")):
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
    grid[0, 1].legend(frameon=False, ncol=3, loc="lower right", bbox_to_anchor=(1.0, 1.1))
    grid[1, 0].set_ylabel(say("Level against the strongest partial (dB)", "いちばん強い倍音に対する大きさ（dB）"))
    for axes in grid[2]:
        axes.set_xlabel(say("Partial", "倍音の番号"))
    return figure


def rows_of(say, rows, draw, label, title, log=False):
    figure, axes = plt.subplots(figsize=(9, 13))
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
        say("Loud notes against soft notes", "強い音と弱い音の違い"), True)
    figure.axes[0].set_xticks([100, 200, 500, 1000, 2000, 5000], ["100", "200", "500", "1000", "2000", "5000"])
    figure.axes[0].set_xticks([], minor=True)
    return figure


def scores(say):
    rows = sorted(read("scores.csv"), key=lambda r: float(r["old"]) - float(r["new"]))
    return rows_of(say, rows, lambda axes, y, r: pair(axes, y, [float(r["old"]), float(r["new"])], (GREY, BLUE),
                                                      ("I-077", say("This study", "今回"))),
                   say("Score for the instrument's own name (0 to 1)", "その楽器の名前に付いた点（0〜1）"),
                   say("The classifier scores some higher, some lower", "判定AIの点は、上がった楽器も下がった楽器もある"))


def charts(out):
    for name, draw in (("tubes", tubes), ("harmonics", harmonics), ("bright", bright), ("scores", scores)):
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
