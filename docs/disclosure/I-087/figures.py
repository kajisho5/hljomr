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


def draw(level, start, end, path, height=3.1, marks=(), step=2):
    figure = plt.figure(figsize=(7.2, height), dpi=140, facecolor=DARK)
    axes = figure.add_axes([.105, .125, .875, .835])
    axes.imshow(level, origin="lower", aspect="auto", vmin=-80, vmax=0, extent=[start, end, 0, 8], cmap="magma",
                interpolation="bilinear")
    axes.set(xlim=(start, end), ylim=(0, 8))
    axes.set_yticks([0, 2, 4, 6, 8], ["0", "2", "4", "6", "8 kHz"])
    ticks = list(np.arange(np.ceil(start / step) * step, end - .02 * (end - start), step))
    axes.set_xticks(ticks, [f"{x:g}" for x in ticks[:-1]] + [f"{ticks[-1]:g} s"])
    axes.tick_params(colors=LIGHT, labelsize=14, length=0, pad=5)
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
            draw(cut(5.4, 13), 5.4, 13, out / "spectrograms/read-piano.webp", 3.9, step=1, marks=[
                (1, (8.5, 7.0), (7.66, 6.2)), (2, (8.9, 4.6), (7.85, 3.3)), (3, (11.6, 3.2), (11.2, 1.25)),
                (4, (12.3, .35), (11.75, .3))])
        if (name, kind) == ("violin", "new"):
            draw(cut(.8, 5), .8, 5, out / "spectrograms/read-violin.webp", 3.9, step=1, marks=[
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


def bow_map(out):
    table = list(csv.DictReader((HERE / "bow_map.csv").open()))
    figure, grid = plt.subplots(2, 3, figsize=(10.5, 8.2), dpi=150, sharey=True)
    for column, string in enumerate(["violin D4", "violin E5", "cello C2"]):
        for axes, kind, field, label in zip(grid[:, column], ("speed", "position"), ("speed_m_s", "bow_position"),
                                            ("Bow speed (m/s)", "Distance from the bridge / string length")):
            rows = [r for r in table if (r["string"], r["map"]) == (string, kind)]
            groups = {"one": [], "more": [], "fewer": [], "none": []}
            for r in rows:
                slips = float(r["slips_per_period"])
                name = "one" if regular(r) else "none" if slips < .05 else "fewer" if slips < .9 else "more"
                groups[name].append((float(r[field]), float(r["force_over_limit"])))
            for name, marker, size, colour in (("one", "s", 62, "#111317"), ("more", "+", 30, "#8a8f98"),
                                               ("fewer", "_", 34, "#8a8f98"), ("none", ".", 9, "#8a8f98")):
                if groups[name]:
                    axes.scatter(*zip(*groups[name]), marker=marker, s=size, c=colour, linewidths=1.1)
            axes.set(xscale="log", yscale="log", xlabel=label, title=string if kind == "speed" else "")
            ticks = [.02, .05, .1, .2, .5] if kind == "speed" else [.03, .05, .1, .2]
            axes.set_xticks(ticks, [f"{x:g}" for x in ticks])
            axes.set_yticks([.05, .1, .2, .5, 1, 2], ["0.05", "0.1", "0.2", "0.5", "1", "2"])
            axes.minorticks_off()
            axes.spines[["top", "right"]].set_visible(False)
        grid[0, column].title.set_fontweight("bold")
    for axes in grid[:, 0]:
        axes.set_ylabel("Bow force / limit")
    figure.tight_layout()
    figure.savefig(out / "bow-map.png")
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
    bow_map(out)
