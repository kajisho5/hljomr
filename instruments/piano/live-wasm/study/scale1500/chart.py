"""Small, self-contained paired bars on a shared dB scale."""

from html import escape

from report import read, root

rows = {
    (int(r["lo"]), int(r["hi"]), r["metric"]): r
    for r in read("summary.csv")
    if r["v"] == "0"
}
parts = [
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 940 498" role="img" aria-labelledby="title">',
    '<title id="title">Mean absolute differences from the reference by register and model, in dB</title>',
    '<rect width="940" height="498" rx="12" fill="#faf9f5"/>',
    '<g font-family="Arial, sans-serif">',
]
ink = "#162f38"
old = "#758194"
new = "#007461"


def text(x, y, s, size=14, color=ink, bold=False):
    parts.append(
        f'<text x="{x}" y="{y}" font-size="{size}" fill="{color}" font-weight="{700 if bold else 400}">{escape(str(s))}</text>'
    )


text(24, 35, "88 keys    /    Distance from the reference", 23, bold=True)
text(24, 61, "Mean absolute error in dB. Shorter bars indicate a closer match.", 15)
for i, (label, color) in enumerate([("1400", old), ("1500", new)]):
    x = 710 + i * 96
    parts.append(f'<rect x="{x}" y="32" width="22" height="10" rx="2" fill="{color}"/>')
    text(x + 29, 43, label, 16, color, True)
parts.append('<rect x="14" y="111" width="912" height="58" rx="5" fill="#e7efeb"/>')
for i, label in enumerate(
    ["REGISTER", "RELATIVE LEVEL", "OVERTONE RATIO", "TAIL AT ~1 SECOND"]
):
    text([24, 175, 430, 685][i], 97, label, 13, ink, True)
for j, (lo, hi, label) in enumerate(
    [
        (21, 108, "All keys"),
        (21, 35, "A0 – B1"),
        (36, 52, "C2 – E3"),
        (53, 76, "F3 – E5"),
        (77, 92, "F5 – G♯6"),
        (93, 108, "A6 – C8"),
    ]
):
    y = 126 + 56 * j
    text(24, y + 10, label, 16, ink, True)
    text(24, y + 29, "n = " + rows[lo, hi, "rms"]["n"], 13)
    for i, c in enumerate(["rms", "upper", "tail"]):
        x = 175 + 255 * i
        for b, color in enumerate([old, new]):
            value = float(rows[lo, hi, c]["mae" + str(1400 + 100 * b)])
            w = 19 * value
            q = y + b * 19
            parts.append(
                f'<rect x="{x}" y="{q}" width="{w:.2f}" height="11" rx="2" fill="{color}"/>'
            )
            text(
                round(x + w + 6),
                q + 11,
                f"{value:.2f}",
                14,
                color if b else ink,
                b == 1,
            )
text(
    24,
    477,
    "n counts usable key and velocity pairs. Nine pairs excluded. Level is median-aligned per velocity.",
    14,
)
parts.extend(["</g>", "</svg>"])
(root / "comparison.svg").write_text("\n".join(parts) + "\n")
