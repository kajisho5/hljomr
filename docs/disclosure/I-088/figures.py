"""Draw the charts of this paper from contacts.csv and the measurements published in I-087.

usage: figures.py OUT
Needs NumPy, Matplotlib and the fonts Liberation Serif and Noto Serif CJK JP.
"""
import csv
import sys
from pathlib import Path

import matplotlib
import numpy as np

matplotlib.use("Agg")
import matplotlib.pyplot as plt

HERE = Path(__file__).resolve().parent
DATA = HERE.parent / "I-087"
BLUE, ORANGE, GREEN, BLACK, GREY = "#1f5fae", "#d9601f", "#00a884", "#111", "#777"
STYLE = {"mathtext.fontset": "stix", "font.size": 8.5, "axes.labelsize": 8.5, "xtick.labelsize": 7.5, "ytick.labelsize": 7.5,
         "legend.fontsize": 7.5, "axes.linewidth": .6, "xtick.direction": "in", "ytick.direction": "in", "xtick.major.width": .5,
         "ytick.major.width": .5, "svg.fonttype": "path", "svg.hashsalt": "I-088", "axes.unicode_minus": False}


def read(name):
    with ((HERE if name == "contacts.csv" else DATA) / name).open() as f:
        return list(csv.DictReader(f))


def column(rows, name):
    return np.array([float(r[name]) for r in rows])


def ticks(axis, values):
    axis.set_ticks(values, [f"{x:g}" for x in values])
    axis.set_ticks([], minor=True)


def tag(axes, text):
    axes.text(0, 1.03, text, transform=axes.transAxes, fontsize=9.5, fontweight="bold", va="bottom")


def hammer(say):
    figure, (wave, peak, contact) = plt.subplots(1, 3, figsize=(7.1, 2.55), width_ratios=(1.35, 1, 1))
    rows = read("hammer_force.csv")
    time = column(rows, "time_ms")
    for speed, line, colour in (("5", "-", BLACK), ("2", "--", BLUE), ("0.8", "-.", ORANGE)):
        force = column(rows, f"force_{speed}_m_s_n")
        end = np.nonzero(force > .02 * force.max())[0][-1] + 60
        wave.plot(time[:end], force[:end], line, color=colour, lw=1.3, label=f"{speed} m/s")
    wave.set(xlim=(0, 3), ylim=(0, 65), xlabel=say("Time (ms)", "時間 (ms)"), ylabel=say("Contact force (N)", "接触力 (N)"))
    wave.legend(frameon=False, title=say("Impact velocity", "打弦速度"), title_fontsize=8)
    tag(wave, "(a)")
    rows = [r for r in read("contacts.csv") if (r["key"], r["speed_m_s"]) == ("60", "2")]
    series = (("felt stiffness", "o", BLUE, say("Felt stiffness $K$", "フェルト剛性 $K$")),
              ("felt loss", "s", GREY, say("Felt loss $\\tau_f$", "フェルト損失 $\\tau_f$")),
              ("shank compliance", "^", ORANGE, say("Shank compliance", "シャンクのコンプライアンス")),
              ("hammer mass", "D", BLACK, say("Hammer mass $m$", "ハンマー質量 $m$")))
    for axes, field, label, letter in ((peak, "peak_n", say("Peak force (N)", "最大接触力 (N)"), "(b)"),
                                       (contact, "contact_ms", say("Contact duration (ms)", "接触時間 (ms)"), "(c)")):
        for name, marker, colour, text in series:
            part = [r for r in rows if r["value"] == name]
            factor, value = column(part, "factor"), column(part, field)
            above = factor > 0
            axes.plot(factor[above], value[above], marker + "-", color=colour, ms=3.6, lw=1, label=text)
            if not above.all():  # a factor of zero has no place on a logarithmic axis
                axes.plot([.125], value[~above], marker, color=colour, ms=3.6, mfc="white")
        axes.set(xscale="log", xlabel=say("Scale factor", "倍率"), ylabel=label)
        axes.set_xticks([.125, .25, .5, 1, 2, 4], ["0", ".25", ".5", "1", "2", "4"])
        axes.set_xticks([], minor=True)
        tag(axes, letter)
    figure.legend(*peak.get_legend_handles_labels(), loc="lower center", ncol=4, frameon=False, columnspacing=1.2, handletextpad=.4)
    figure.tight_layout(rect=(0, .09, 1, 1), w_pad=.8)
    return figure


def body(say):
    figure, (left, right) = plt.subplots(1, 2, figsize=(7.1, 2.7))
    rows = read("pluck_release.csv")
    for point, marker in (("0.05", "o"), ("0.1", "s"), ("0.154", "^"), ("0.25", "D"), ("0.5", "v")):
        part = [r for r in rows if r["point"] == point]
        main = point == "0.154"
        left.plot(column(part, "release_ms"), column(part, "above_2_khz_db"), marker + "-", color=BLUE if main else GREY,
                  lw=1.4 if main else .8, ms=3.2, label=point)
    left.set(xscale="log", ylim=(-88, -20), xlabel=say("Release time $t_r$ (ms)", "リリース時間 $t_r$ (ms)"),
             ylabel=say("Relative power above 2 kHz (dB)", "2 kHz超の相対パワー (dB)"))
    ticks(left.xaxis, [.02, .05, .1, .2, .5, 1, 2])
    left.legend(frameon=False, title=say("Plucking point $x/L$", "撥弦位置 $x/L$"), title_fontsize=8, loc="lower left")
    tag(left, "(a)")
    rows = read("body_mobility.csv")
    hz = column(rows, "frequency_hz")
    right.plot(hz, column(rows, "banjo_s_kg"), color=ORANGE, lw=.9, label=say("Banjo", "バンジョー"))
    right.plot(hz, column(rows, "classical_guitar_s_kg"), color=BLUE, lw=.9, ls=(0, (4, 1)), label=say("Classical guitar", "クラシックギター"))
    right.set(xscale="log", yscale="log", xlim=(60, 6000), xlabel=say("Frequency (Hz)", "周波数 (Hz)"), ylabel="Re $Y$ (s/kg)")
    right.set_xticks([100, 200, 500, 1000, 2000, 5000], ["100", "200", "500", "1k", "2k", "5k"])
    right.set_xticks([], minor=True)
    right.legend(frameon=False, loc="lower right")
    tag(right, "(b)")
    figure.tight_layout(w_pad=1.5)
    return figure


def motion(say):
    figure, both = plt.subplots(1, 2, figsize=(7.1, 2.05), sharey=True)
    rows = read("bow_motion.csv")
    time = column(rows, "time_ms")
    for axes, share, letter in zip(both, ("0.4", "0.12"), "ab"):
        axes.plot(time, column(rows, f"sliding_speed_{share}_of_limit_m_s"), color=BLACK, lw=1)
        axes.set(xlim=(0, time[-1]), ylim=(0, 1.5), xlabel=say("Time (ms)", "時間 (ms)"))
        tag(axes, f"({letter}) $\\ell$ = {share}")
    both[0].set_ylabel(say("Sliding speed (m/s)", "滑り速度 (m/s)"))
    figure.tight_layout(w_pad=1.5)
    return figure


def regime(row):
    slips = float(row["slips_per_period"])
    if abs(slips - 1) <= .1 and float(row["even_slips"]) >= .9:
        return "single"
    return "none" if slips < .05 else "fewer" if slips < .9 else "more"


def bow_map(say):
    rows = read("bow_map.csv")
    regimes = {"single": (say("Single slip (one regular slip per period)", "単一滑り（1周期に1回の規則的な滑り）"), "s", 9, BLUE),
               "more": (say("Multiple or irregular slips", "多重または不規則な滑り"), "+", 11, ORANGE),
               "fewer": (say("Fewer than one slip per period", "1周期あたり1回未満"), "_", 11, BLACK),
               "none": (say("No stick–slip cycle (stuck or sliding throughout)", "固着と滑りの周期なし（固着または滑りが継続）"), ".", 3, BLACK)}
    strings = (("violin D4", say("Violin, D4", "バイオリン D4")), ("violin E5", say("Violin, E5", "バイオリン E5")),
               ("cello C2", say("Cello, C2", "チェロ C2")))
    # speed and relative force from soft to loud in I-086, whose force never uses a speed below 0.05 m/s
    settings = {"violin": ((.069, .239), (.53, .78)), "cello": ((.039, .135), (.36, .552))}
    figure, grid = plt.subplots(2, 3, figsize=(7.1, 5.2), sharey=True)
    for i, (string, name) in enumerate(strings):
        for j, (kind, field) in enumerate((("speed", "speed_m_s"), ("position", "bow_position"))):
            axes = grid[j, i]
            part = [r for r in rows if (r["string"], r["map"]) == (string, kind)]
            for key, (_, marker, size, colour) in regimes.items():
                some = [r for r in part if regime(r) == key]
                if some:
                    axes.scatter(column(some, field), column(some, "force_over_limit"), marker=marker, s=size, c=colour, linewidths=.7)
            axes.axhspan(.3, .5, color="#000", alpha=.07, lw=0)
            axes.set(xscale="log", yscale="log", xlabel=say("Bow speed $v_b$ (m/s)", "弓速 $v_b$ (m/s)") if kind == "speed"
                     else say("Bow position $\\beta$", "弓の相対位置 $\\beta$"))
            ticks(axes.xaxis, [.02, .05, .1, .2, .5] if kind == "speed" else [.03, .05, .1, .2])
            ticks(axes.yaxis, [.05, .1, .2, .5, 1, 2])
            tag(axes, f"({'abcdef'[3 * j + i]}) {name}")
            if kind == "speed":
                x, y = (np.linspace(*ends, 200) for ends in settings[string.split()[0]])
                y = y * np.maximum(x, .05) / x
                axes.plot(x, y, "o-", color="white", lw=4, ms=6, markevery=[0, -1])
                axes.plot(x, y, "o-", color=GREEN, lw=1.8, ms=4, markevery=[0, -1])
    for axes in grid[:, 0]:
        axes.set_ylabel(say("Relative bow force $\\ell=N/N_{\\mathrm{max}}$", "相対弓圧 $\\ell=N/N_{\\mathrm{max}}$"))
    marks = [plt.Line2D([], [], ls="", marker=m, ms=3 if m == "." else 5, color=c, label=text) for text, m, _, c in regimes.values()]
    marks.append(plt.Line2D([], [], color=GREEN, marker="o", lw=1.8, ms=4, label=say("Setting used in the synthesizer", "合成器の設定値")))
    figure.legend(handles=marks, loc="lower center", ncol=2, frameon=False)
    figure.tight_layout(rect=(0, .105, 1, 1), h_pad=1)
    return figure


if __name__ == "__main__":
    out = Path(sys.argv[1])
    for language, font in (("en", "Liberation Serif"), ("ja", "Noto Serif CJK JP")):
        with plt.rc_context({**STYLE, "font.family": font}):
            for name, draw in (("hammer", hammer), ("body", body), ("motion", motion), ("map", bow_map)):
                figure = draw(lambda en, ja: en if language == "en" else ja)
                figure.savefig(out / f"{name}.{language}.svg", metadata={"Date": None})
                plt.close(figure)
