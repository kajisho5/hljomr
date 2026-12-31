from run import dest, read, db, np
import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt, csv
from matplotlib.font_manager import FontProperties
from scipy.signal import butter, sosfiltfilt

font = FontProperties(fname="C:/Windows/Fonts/YuGothM.ttc")
bold = FontProperties(fname="C:/Windows/Fonts/YuGothB.ttc")
fg = "#152f37"
grey = "#435e65"
fig = plt.figure(figsize=(8, 10.6), dpi=155, facecolor="#fcfaf5")


def caption(x, y, text, size, heavy=False):
    fig.text(
        x,
        y,
        text,
        fontsize=size,
        color=fg if heavy else grey,
        fontproperties=bold if heavy else font,
    )


caption(
    0.085,
    0.952,
    "NOCTURNE     /     GRAND                                 EXP-PNO 1853–1862",
    11,
    True,
)
caption(0.085, 0.894, "次の打鍵が、余韻に埋もれるとき", 23, True)
caption(
    0.085, 0.852, "直後 0〜35 ms と打鍵前 38〜8 ms の音量差。第4〜9打の中央値。", 11
)
a = fig.add_axes([0.105, 0.55, 0.35, 0.21])
b = fig.add_axes([0.59, 0.55, 0.35, 0.21])
c = fig.add_axes([0.105, 0.147, 0.835, 0.21])
rows = list(csv.DictReader((dest / "Gap.csv").open(encoding="utf-8-sig")))
series = [
    ("Body", "1850", "#8e929a"),
    ("Full", "1860", "#bd4a24"),
    ("Pt", "Pianoteq 9  FX off", "#00776e"),
]
for ax in [a, b, c]:
    ax.set_facecolor("#fcfaf5")
    ax.spines[:].set_visible(False)
    ax.grid(axis="y", color="#dae1df")
    ax.tick_params(colors=grey, length=0, pad=8, labelsize=10)
for ax, k, g in [(a, 67, 233), (b, 68, 251)]:
    ax.set_title(
        ("G4" if k == 67 else "G#4") + "    /    dB",
        loc="left",
        fontsize=12,
        color=fg,
        pad=10,
    )
    ax.set_ylim(-0.25, 5.1)
    ax.set_xlim(-0.25, 2.25)
    ax.set_xticks([0, 1, 2], [f"{q} ms" for q in [g - 1, g, g + 1]])
    for j, (n, label, color) in enumerate(series):
        v = [
            float(r["rise"])
            for r in rows
            if r["name"] == n and int(r["key"]) == k and abs(int(r["gap"]) - g) <= 1
        ]
        ax.plot(
            v,
            label=label,
            color=color,
            lw=2.2 if j else 1.6,
            ls=["--", "-", "-"][j],
            marker=["s", "o", "^"][j],
            ms=6,
        )
        if j == 1:
            ax.text(
                1,
                v[1] + (1.5 if k == 67 else 0.28),
                f"{v[1]:.2f}",
                ha="center",
                color=color,
                fontsize=11,
                weight="bold",
            )
fig.legend(
    *a.get_legend_handles_labels(),
    loc="upper center",
    bbox_to_anchor=(0.48, 0.845),
    ncol=3,
    frameon=False,
    labelcolor=fg,
    fontsize=11,
)
caption(0.085, 0.453, "G♯4 の第3部分音は、谷の位置も移動した", 16, True)
caption(0.085, 0.416, "単音 v76。最初の 50〜150 ms に対する音量変化（dB）。", 11)
for j, (n, label, color) in enumerate(series):
    y = read(n, 68)[7200:]
    f = 440 * 2 ** (-1 / 12) * 3
    x = sosfiltfilt(
        butter(4, [f - 25, f + 25], fs=48000, btype="bandpass", output="sos"), y, axis=0
    )
    p = np.mean(x.reshape(-1, 480, 2) ** 2, axis=(1, 2))
    v = np.convolve(p, np.ones(10) * 0.1, "valid")
    c.plot(
        0.05 + np.arange(len(v)) * 0.01,
        db(v / v[5]),
        color=color,
        ls="--" if not j else "-",
        lw=1.5 if not j else 2,
    )
c.set_xlim(0.1, 4.5)
c.set_xticks([0.1, 1, 2, 3, 4, 4.5])
c.set_ylim(-58, 6)
caption(
    0.105, 0.073, "打鍵からの時間（秒）　　100 ms 平均、10 ms ごと、整数倍の ±25 Hz", 10
)
caption(
    0.105, 0.035, "Pianoteq は比較用の物理モデル。生ピアノの測定値ではありません。", 10
)
fig.savefig(dest / "Motion.png")
