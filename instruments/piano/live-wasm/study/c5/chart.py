"""Overlay the measured mid-strength fundamentals, aligned at 100 ms."""

from report import compare, root, spectrum, times

spectrum()
curves = compare()
parts = [
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 940 498" role="img" aria-labelledby="title">',
    '<title id="title">When does the fundamental dip, then recover?</title>',
    '<rect width="940" height="498" fill="#faf9f5" rx="10"/>',
    '<g font-family="Arial, sans-serif">',
]
ink = "#153442"
cases = [
    ("ref", "Reference", ink),
    ("1500", "Model 1500", "#b1421c"),
    ("triple", "3× spacing", "#007566"),
]


def text(x, y, s, size=14, color=ink, weight=400, anchor="start"):
    parts.append(
        f'<text x="{x}" y="{y}" font-size="{size}" fill="{color}" font-weight="{weight}" text-anchor="{anchor}">{s}</text>'
    )


def trace(points, color, width):
    path = " ".join(f"{x:.2f},{y:.2f}" for x, y in points)
    parts.append(
        f'<polyline points="{path}" stroke="{color}" fill="none" stroke-width="{width}" stroke-linejoin="round"/>'
    )


text(24, 33, "When does the fundamental dip, then recover?", 23, weight=700)
text(24, 61, "Mid-strength strike   /   Level relative to 100 ms", 15)
for i, (_, label, color) in enumerate(cases):
    x = 433 + 163 * i
    trace([(x, 56), (x + 24, 56)], color, 3)
    text(x + 31, 61, label, 14, color, 700)
for i, (k, label) in enumerate([(71, "B4"), (72, "C5"), (73, "C♯5")]):
    start = 60 + i * 296
    text(start + 126, 103, label, 18, ink, 700, "middle")

    def point(t, value, base=start):
        return base + (t - 100) * 0.126, 126 - (280 / 60) * value

    for db in range(0, -61, -10):
        trace([point(t, db) for t in (100, 2100)], "#d1d6d4", 1)
        if not i:
            text(49, point(0, db)[1] + 4, db, 13, anchor="end")
    for t in [100, 500, 1000, 1500, 2000]:
        trace([point(t, y) for y in (0, -60)], "#d1d6d4", 1)
        text(point(t, 0)[0], 428, t / 1000, 13, anchor="middle")
    for case, _, color in cases:
        v = curves[case, k, 76]
        assert min(v) > -60 and max(v) <= 0
        trace([point(t, y) for t, y in zip(times, v, strict=True)], color, 2.5)
text(24, 466, "Level (dB)   /   Time after onset (seconds)", 14, weight=700)
text(
    912,
    466,
    "3× spacing is a diagnostic setting, not a tuning recommendation.",
    14,
    anchor="end",
)
parts.extend(["</g>", "</svg>"])
(root / "valleys.svg").write_text("\n".join(parts) + "\n")
