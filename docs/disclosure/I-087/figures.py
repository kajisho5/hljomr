"""Play the 24 pieces with the current and the new programs and draw every picture of this study that shows data.

usage: figures.py OUT   (run from the repository root after building the five programs and running `sweep`)
Needs NumPy, Matplotlib, Pillow and the ffmpeg command.
"""
import csv
import re
import subprocess
import sys
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from pathlib import Path

import matplotlib
import numpy as np
from PIL import Image

matplotlib.use("Agg")
import matplotlib.pyplot as plt

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
PIECES = HERE.parent / "I-086/pieces"
RATE, SIZE, HOP = 48000, 4096, 480
PIANO = ["bach", "satie", "chords", "scale"]
PLUCKED = ["classical-guitar", "acoustic-guitar", "ukulele", "mandolin", "bouzouki", "lute", "oud", "banjo",
           "shamisen", "biwa", "sitar", "harp", "harpsichord", "zither"]
BOWED = ["violin", "viola", "cello", "double-bass", "viola-da-gamba", "erhu"]
SECONDS = {**dict.fromkeys(PIANO, 15), **dict.fromkeys(PLUCKED, 9), **dict.fromkeys(BOWED, 11.5)}
BANDS = [(0, 200), (200, 1000), (1000, 3000), (3000, 5000), (5000, 8000)]
DARK, LIGHT = "#101014", "#d6d9de"


def play(job):
    name, kind, out = job
    release = "target/release"
    if name in PIANO:
        engine = {"old": "keisan-grand", "new": "keisan-grand-strike/engine"}[kind]
        program = [ROOT / f"instruments/piano/{engine}/{release}/render"]
    elif kind == "old":
        program = [ROOT / f"shared/keisan/{release}/render", name]
    else:
        crate = "keisan-bow" if name in BOWED else "keisan-pluck"
        program = [ROOT / f"shared/{crate}/{release}/{crate}", name]
    subprocess.run([*program, PIECES / f"{name}.txt", out / f"{name}-{kind}.wav"], check=True,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def loudness(path):
    log = subprocess.run(["ffmpeg", "-hide_banner", "-i", path, "-af", "ebur128", "-f", "null", "-"],
                         capture_output=True, text=True, check=True).stderr
    return float(re.findall(r"I:\s+(-?[\d.]+) LUFS", log)[-1])


def spectrogram(path, seconds):
    """Magnitude per frequency and time at equal loudness. The programs write 32-bit float stereo."""
    data = path.read_bytes()
    sound = np.frombuffer(data[data.index(b"data") + 8:], "<f4").reshape(-1, 2)[:int(seconds * RATE)].mean(1)
    sound = np.r_[np.zeros(SIZE // 2), sound, np.zeros(SIZE // 2)].astype(float)
    window = np.hanning(SIZE)
    frames = [np.abs(np.fft.rfft(sound[i:i + SIZE] * window)) for i in range(0, len(sound) - SIZE, HOP)]
    return np.array(frames).T * 10 ** (-loudness(path) / 20)


def draw(level, start, end, path, height=3.4, marks=(), step=2):
    figure = plt.figure(figsize=(7.6, height), dpi=140, facecolor=DARK)
    low = .62 / height
    axes = figure.add_axes([.1, low, .79, .955 - low])
    image = axes.imshow(level, origin="lower", aspect="auto", vmin=-80, vmax=0, extent=[start, end, 0, 8], cmap="magma",
                interpolation="bilinear")
    axes.set(xlim=(start, end), ylim=(0, 8))
    axes.set_yticks([0, 2, 4, 6, 8])
    axes.set_xlabel("Time (s)", color=LIGHT, fontsize=13, labelpad=3)
    axes.set_ylabel("Frequency (kHz)", color=LIGHT, fontsize=13, labelpad=3)
    scale = figure.colorbar(image, cax=figure.add_axes([.905, low, .018, .955 - low]), ticks=[0, -20, -40, -60, -80])
    scale.ax.set_yticklabels(["0 dB", "−20", "−40", "−60", "−80"])
    scale.ax.tick_params(colors=LIGHT, labelsize=12, length=0, pad=4)
    scale.outline.set_visible(False)
    ticks = list(np.arange(np.ceil(start / step) * step, end - .02 * (end - start), step))
    axes.set_xticks(ticks, [f"{x:g}" for x in ticks])
    axes.tick_params(colors=LIGHT, labelsize=13, length=0, pad=5)
    for spine in axes.spines.values():
        spine.set_visible(False)
    for number, tail, head in marks:
        axes.annotate("", head, tail, arrowprops=dict(arrowstyle="-|>", color="white", lw=1.8, shrinkA=13, shrinkB=0,
                                                      mutation_scale=14))
        axes.text(*tail, str(number), ha="center", va="center", fontsize=15, fontweight="bold", color="#111",
                  bbox=dict(boxstyle="circle,pad=.28", fc="white", ec="none"))
    figure.canvas.draw()
    Image.fromarray(np.asarray(figure.canvas.buffer_rgba())[..., :3]).save(path, quality=82, method=6)
    plt.close(figure)


def compare(job):
    name, out = job
    pair = [spectrogram(out / f"{name}-{kind}.wav", SECONDS[name]) for kind in ("old", "new")]
    top = max(x.max() for x in pair)
    hz = np.arange(SIZE // 2 + 1) * RATE / SIZE
    rows = []
    for kind, size in zip(("old", "new"), pair):
        level, end = 20 * np.log10(size / top + 1e-6)[:int(8000 * SIZE / RATE) + 1], size.shape[1] * HOP / RATE
        draw(level, 0, end, out / f"spectrograms/{name}-{kind}.webp")
        cut = lambda a, b: level[:, int(a * RATE / HOP):int(b * RATE / HOP)]
        if (name, kind) == ("chords", "new"):
            draw(cut(5.4, 13), 5.4, 13, out / "spectrograms/read-piano.webp", 4.2, step=1, marks=[
                (1, (8.5, 7.0), (7.66, 6.2)), (2, (8.9, 4.6), (7.85, 3.3)), (3, (11.6, 3.2), (11.2, 1.25)),
                (4, (12.3, .35), (11.75, .3))])
        if (name, kind) == ("violin", "new"):
            draw(cut(.8, 5), .8, 5, out / "spectrograms/read-violin.webp", 4.2, step=1, marks=[
                (5, (1.35, 5.2), (1.14, 4.4)), (6, (2.55, 7.55), (1.93, 7.25)), (7, (4.05, 5.0), (4.38, 4.0)),
                (8, (2.75, 1.2), (2.5, .8))])
        power = size ** 2
        band = [10 * np.log10(power[(hz >= a) & (hz < b)].sum() / size.shape[1] + 1e-12) for a, b in BANDS]
        part = power[(hz >= 2000) & (hz < 6000)] + 1e-12
        flat = np.median(10 * np.log10(np.exp(np.log(part).mean(0)) / part.mean(0)))
        rows.append([name, {"old": "current", "new": "I-086"}[kind], *(f"{x:.1f}" for x in band),
                     f"{(power * hz[:, None]).sum() / power.sum():.0f}", f"{flat:.1f}"])
    return rows


def regular(row):
    """One slip per period: the mean is within 10% of one, and 90% of the slips are evenly spaced."""
    return abs(float(row["slips_per_period"]) - 1) <= .1 and float(row["even_slips"]) >= .9


INK, SOFT, GRID = "#191919", "#666666", "#e4e4e4"
BLUE, ORANGE, AQUA = "#257de0", "#f47230", "#00b894"
FONTS = {"en": ["Geist", "DejaVu Sans"], "ja": ["Noto Sans CJK JP"]}


def read(name):
    with (HERE / name).open() as f:
        return list(csv.DictReader(f))


def column(rows, name):
    return np.array([float(r[name]) for r in rows])


def clean(axes, grid="both"):
    axes.grid(True, axis=grid, color=GRID, lw=.8)
    axes.set_axisbelow(True)
    axes.spines[["top", "right"]].set_visible(False)
    for spine in axes.spines.values():
        spine.set_color("#b5b5b5")
    axes.tick_params(colors=SOFT, length=0, pad=6)
    axes.xaxis.label.set_color(INK)
    axes.yaxis.label.set_color(INK)


def plain_ticks(axis, values):
    axis.set_ticks(values, [f"{x:g}" for x in values])
    axis.set_ticks([], minor=True)


def hammer_force(say):
    rows = read("hammer_force.csv")
    time = column(rows, "time_ms")
    figure, axes = plt.subplots(figsize=(9, 5))
    for speed, colour, tone in (("5", "#144f93", say("Hard", "強く")), ("2", BLUE, say("Medium", "中くらい")), ("0.8", "#86b6ee", say("Soft", "弱く"))):
        force = column(rows, f"force_{speed}_m_s_n")
        top, over = force.argmax(), np.nonzero(force > .02 * force.max())[0]
        keep = slice(0, over[-1] + 60)
        axes.plot(time[top], force[top], "o", color=colour, ms=8, mec="white", mew=1.5)
        length = time[over[-1]] - time[over[0]]
        axes.plot(time[keep], force[keep], color=colour, lw=2.4, zorder=1.9,
                  label=say(f"{tone}, {speed} m/s: peak {force[top]:.0f} N, contact {length:.1f} ms",
                            f"{tone}（毎秒{speed} m）：最大 {force[top]:.0f} N、触れる時間 {length:.1f} ミリ秒"))
    axes.set(xlim=(0, 3), ylim=(0, 68), xlabel=say("Time since the hammer met the string (ms)", "ハンマーが弦に触れてからの時間（ミリ秒）"),
             ylabel=say("Force on the string (N)", "弦を押す力（N）"))
    axes.legend(loc="upper right", frameon=True, framealpha=1, edgecolor="white", labelcolor=INK)
    axes.set_title(say("A harder blow pushes more and lets go sooner", "強く弾くほど、力は大きく、早く離れる"))
    clean(axes)
    return figure


def hammer_sweep(say):
    rows = [r for r in read("hammer_sweep.csv") if (r["key"], r["speed_m_s"]) == ("60", "2")]
    names = [("felt stiffness", say("Felt stiffness", "フェルトの硬さ")), ("felt loss", say("Felt loss", "フェルトの損失")),
             ("shank compliance", say("Shank flexibility", "柄のしなりやすさ")), ("hammer mass", say("Hammer mass", "ハンマーの重さ"))]
    figure, both = plt.subplots(1, 2, figsize=(10.5, 4.6), sharey=True)
    for axes, field, label in zip(both, ("peak_n", "contact_ms"),
                                  (say("Largest force (N)", "力の最大値（N）"), say("Time touching the string (ms)", "弦に触れる時間（ミリ秒）"))):
        base = float(next(r[field] for r in rows if r["factor"] == "1"))
        axes.axvline(base, color=SOFT, lw=1.2, ls=(0, (4, 3)))
        for y, (name, _) in enumerate(names):
            part = [r for r in rows if r["value"] == name]
            value, factor = column(part, field), [r["factor"] for r in part]
            axes.plot([value.min(), value.max()], [y, y], color=BLUE, lw=3, alpha=.35, solid_capstyle="round")
            axes.plot(value, [y] * len(value), "o", color=BLUE, ms=8, mec="white", mew=1.5)
            for k in (0, len(part) - 1):
                place, side = (0, 11), "center"  # above its own dot, or beside it at the end of the row
                if value[k] == value.min():
                    place, side = (-9, 0), "right"
                elif value[k] == value.max():
                    place, side = (9, 0), "left"
                axes.annotate(f"×{factor[k]}", (value[k], y), place, textcoords="offset points", ha=side, va="center",
                              color=INK, fontsize=12)
        axes.set(xlabel=label, ylim=(3.6, -.75))
        axes.margins(x=.21)
        clean(axes, "x")
        axes.text(base, -.62, say(" I-086 setting", " I-086の値"), color=SOFT, fontsize=12, va="center")
    both[0].set_yticks(range(4), [n[1] for n in names], color=INK)
    figure.suptitle(say("The weight and the flexible shank change the blow most", "打つ力を大きく変えるのは、重さと柄のしなり"))
    return figure


def pluck(say):
    rows = read("pluck_release.csv")
    figure, axes = plt.subplots(figsize=(9, 5))
    for point in ("0.05", "0.1", "0.154", "0.25", "0.5"):
        part = [r for r in rows if r["point"] == point]
        x, y = column(part, "release_ms"), column(part, "above_2_khz_db")
        main = point == "0.154"
        axes.plot(x, y, "o-" if main else "-", color=BLUE if main else "#b0b4ba", lw=2.4 if main else 1.6, ms=7,
                  mec="white", mew=1.2, zorder=3 if main else 2)
    for at, text in ((.22, say("I-086 guitar,\nhard pluck", "I-086のギター\n強く")), (.6, say("soft pluck", "弱く"))):
        axes.axvline(at, color=SOFT, lw=1.2, ls=(0, (4, 3)))
        axes.text(at * 1.04, -17, text, color=SOFT, fontsize=12, va="top")
    axes.text(.021, -44, say("Plucked at 15% of the string", "弦の端から15%の所をはじく"), color=INK, va="top")
    axes.text(.021, -22, say("Grey: plucked at 5, 10, 25 and 50%", "灰色：5・10・25・50%の所"), color=SOFT, fontsize=12, va="top")
    axes.set(xscale="log", xlim=(.018, 2.2), ylim=(-90, -15),
             xlabel=say("Time the finger takes to let go (ms)", "指が弦を放すのにかかる時間（ミリ秒）"),
             ylabel=say("Share of the sound above 2 kHz (dB)", "2 kHzより高い音の割合（dB）"))
    plain_ticks(axes.xaxis, [.02, .05, .1, .2, .5, 1, 2])
    axes.set_title(say("A slower release makes a softer, darker tone", "ゆっくり放すほど、高い音が減ってやわらかくなる"))
    clean(axes)
    return figure


def body(say):
    rows = read("body_mobility.csv")
    hz = column(rows, "frequency_hz")
    figure, axes = plt.subplots(figsize=(9, 5))
    for field, colour, name in (("banjo_s_kg", ORANGE, say("Banjo (skin)", "バンジョー（皮）")),
                                ("classical_guitar_s_kg", BLUE, say("Classical guitar (wood)", "クラシックギター（木）"))):
        axes.plot(hz, column(rows, field), color=colour, lw=1.8, label=name)
    axes.set(xscale="log", yscale="log", xlim=(60, 6000), xlabel=say("Frequency (Hz)", "音の高さ（Hz）"),
             ylabel=say("Mobility at the bridge (m/s per N)", "駒の動きやすさ（1 Nで動く速さ m/s）"))
    plain_ticks(axes.xaxis, [100, 200, 500, 1000, 2000, 5000])
    plain_ticks(axes.yaxis, [.0001, .001, .01, .1, 1])
    axes.legend(loc="lower right", frameon=False, labelcolor=INK)
    axes.set_title(say("From 200 Hz to 3 kHz, skin moves more easily on average",
                       "200 Hz〜3 kHzでは、皮の胴が平均して動きやすい"))
    clean(axes)
    return figure


def bow_motion(say):
    rows = read("bow_motion.csv")
    time = column(rows, "time_ms")
    figure, both = plt.subplots(2, 1, figsize=(9, 6.6), sharex=True, sharey=True)
    for axes, field, title in zip(both, ("0.4", "0.12"), (say("Enough force (0.4 of the limit): one slip per period", "力がちょうどよい（上限の0.4倍）：1周期に1回滑る"),
                                                         say("Too light (0.12 of the limit): several slips per period", "弱すぎる（上限の0.12倍）：1周期に何回も滑る"))):
        speed = column(rows, f"sliding_speed_{field}_of_limit_m_s")
        axes.fill_between(time, speed, color=ORANGE, alpha=.3, lw=0)
        axes.plot(time, speed, color=ORANGE, lw=2)
        axes.set_title(title, loc="left", fontsize=14)
        axes.set(xlim=(0, time[-1]), ylim=(0, 1.75), ylabel=say("Sliding speed (m/s)", "滑る速さ（m/s）"))
        clean(axes)
    speed = column(rows, "sliding_speed_0.4_of_limit_m_s")
    starts = time[1:][(speed[1:] > .05) & (speed[:-1] <= .05)]
    starts = [s for k, s in enumerate(starts) if k == 0 or s - starts[k - 1] > 1]
    a, b = starts[1], starts[2]
    both[0].annotate("", (a, 1.48), (b, 1.48), arrowprops=dict(arrowstyle="<->", color=INK, lw=1.4, shrinkA=0, shrinkB=0))
    both[0].text((a + b) / 2, 1.53, say(f"one period, {b - a:.1f} ms", f"1周期 {b - a:.1f} ミリ秒"), ha="center", va="bottom", color=INK, fontsize=12)
    both[0].text((a + b) / 2 + .25, .1, say("held by the bow", "弓につかまれている"), ha="center", color=SOFT, fontsize=12)
    both[0].annotate(say("slipping", "滑っている"), (starts[2] + .12, .75), (starts[2] - .35, .75), ha="right", va="center", color=INK, fontsize=12,
                     arrowprops=dict(arrowstyle="-", color=SOFT, lw=1))
    both[1].set_xlabel(say("Time (ms)", "時間（ミリ秒）"))
    return figure


def regular(row):
    """One slip per period: the mean is within 10% of one, and 90% of the slips are evenly spaced."""
    return abs(float(row["slips_per_period"]) - 1) <= .1 and float(row["even_slips"]) >= .9


def bow_map(say):
    table = read("bow_map.csv")
    names = {"violin D4": say("Violin, D4", "バイオリン D4"), "violin E5": say("Violin, E5", "バイオリン E5"), "cello C2": say("Cello, C2", "チェロ C2")}
    kinds = {"one": (say("One even slip per period: normal tone", "1周期に1回滑る：普通の音"), "s", 62, BLUE),
             "more": (say("More slips, or uneven ones", "何回も滑る、または不規則"), "+", 34, "#c65a1e"),
             "fewer": (say("Fewer slips than periods", "滑りが1周期に1回より少ない"), "_", 38, INK),
             "none": (say("No slip", "滑らない"), ".", 10, INK)}
    play = {"violin": ((.069, .53), (.239, .78)), "cello": ((.039, .36), (.135, .552))}
    figure, grid = plt.subplots(2, 3, figsize=(12.5, 9.6), sharey=True)
    for place, (string, name) in enumerate(names.items()):
        for axes, kind, field, label in zip(grid[:, place], ("speed", "position"), ("speed_m_s", "bow_position"),
                                            (say("Bow speed (m/s)", "弓の速さ（m/s）"), say("Bow position (bridge = 0, middle = 0.5)", "弓の位置（駒が0、弦の真ん中が0.5）"))):
            groups = {k: [] for k in kinds}
            for r in (r for r in table if (r["string"], r["map"]) == (string, kind)):
                slips = float(r["slips_per_period"])
                group = "one" if regular(r) else "none" if slips < .05 else "fewer" if slips < .9 else "more"
                groups[group].append((float(r[field]), float(r["force_over_limit"])))
            for group, (_, marker, size, colour) in kinds.items():
                if groups[group]:
                    axes.scatter(*zip(*groups[group]), marker=marker, s=size, c=colour, linewidths=1.2)
            axes.set(xscale="log", yscale="log", xlabel=label)
            plain_ticks(axes.xaxis, [.02, .05, .1, .2, .5] if kind == "speed" else [.03, .05, .1, .2])
            plain_ticks(axes.yaxis, [.05, .1, .2, .5, 1, 2])
            clean(axes)
            axes.grid(False)
            if kind == "speed":
                axes.set_title(name, fontsize=15)
                (x, y), (u, v) = play[string.split()[0]]
                axes.plot([x, u], [y, v], color="white", lw=7, solid_capstyle="round", zorder=4)
                axes.plot([x, u], [y, v], "o-", color=AQUA, lw=3.4, ms=9, mec="white", mew=1.4, zorder=5)
    for axes in grid[:, 0]:
        axes.set_ylabel(say("Bow force (1 = theoretical limit)", "弓の力（1が理論上の上限）"))
    marks = [plt.Line2D([], [], ls="", marker=m, ms=9 if m != "." else 5, mew=1.6, color=c, label=text) for text, m, _, c in kinds.values()]
    marks.append(plt.Line2D([], [], color=AQUA, marker="o", lw=3.4, ms=9, label=say("I-086 setting, soft to loud (without the extra bite)", "I-086の設定。弱く〜強く（弾き始めの増し分は除く）")))
    figure.legend(handles=marks, loc="lower center", ncol=2, frameon=False, labelcolor=INK, fontsize=13)
    figure.suptitle(say("One slip per period is most reliable at 0.3 to 0.5 of the limit", "1周期に1回滑りやすいのは、力が上限の0.3〜0.5倍のとき"))
    figure.tight_layout(rect=(0, .105, 1, 1))
    return figure


def charts(out):
    for name, draw_it in (("hammer-force", hammer_force), ("hammer-sweep", hammer_sweep), ("pluck-release", pluck), ("body", body),
                          ("bow-motion", bow_motion), ("bow-map", bow_map)):
        for language in ("en", "ja"):
            with plt.rc_context({"font.family": FONTS[language], "font.size": 13, "axes.titlesize": 16, "axes.titleweight": "bold",
                                 "figure.titlesize": 17, "figure.titleweight": "bold", "axes.titlepad": 14, "text.color": INK, "axes.labelpad": 8}):
                figure = draw_it((lambda en, ja: en) if language == "en" else (lambda en, ja: ja))
                if name != "bow-map":
                    figure.tight_layout()
                figure.savefig(out / f"{name}.{language}.png", dpi=170, facecolor="white")
                plt.close(figure)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    (out / "spectrograms").mkdir(parents=True, exist_ok=True)
    with ThreadPoolExecutor(4) as pool:
        list(pool.map(play, [(name, kind, out) for name in SECONDS for kind in ("old", "new")]))
    with ProcessPoolExecutor(4) as pool:
        rows = [r for pair in pool.map(compare, [(name, out) for name in SECONDS]) for r in pair]
    with (out / "bands.csv").open("w", newline="") as f:
        table = csv.writer(f, lineterminator="\n")
        table.writerow(["piece", "sound", *(f"{a}_{b}_hz_db" for a, b in BANDS), "centroid_hz", "flatness_2_6_khz_db"])
        table.writerows(rows)
    charts(out)
