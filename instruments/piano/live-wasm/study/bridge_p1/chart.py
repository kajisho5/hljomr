"""A fixed bridge point driven at 2,049 frequencies."""

from math import log10

from report import audit, phase, root

sweep = audit()
parts = [
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 940 498" role="img" aria-labelledby="title">',
    '<title id="title">Driving point mobility and error from reducing high modes</title>',
    '<rect width="940" height="498" fill="#faf9f5" rx="10"/>',
    '<g font-family="Arial, sans-serif">',
]
ink = "#153442"
colors = ["#aa482a", "#74509c", "#007464"]


def text(x, y, s, size=14, color=ink, weight=400, anchor="start"):
    parts.append(
        f'<text x="{x}" y="{y}" font-size="{size}" fill="{color}" font-weight="{weight}" text-anchor="{anchor}">{s}</text>'
    )


def trace(points, color, width):
    path = " ".join(f"{x:.2f},{y:.2f}" for x, y in points)
    parts.append(
        f'<polyline points="{path}" stroke="{color}" fill="none" stroke-width="{width}" stroke-linejoin="round"/>'
    )


def x(f):
    return 80 + 812 * log10(f / 20) / log10(500)


text(24, 32, "D6 bridge location   /   Frequency response", 22, weight=700)
text(
    24,
    59,
    "Real part of driving-point mobility, m/s per N    ·    14,112-mode numerical reference",
    15,
)
for tick in (20, 50, 100, 200, 500, 1000, 2000, 5000, 10000):
    for top, bottom in ((79, 229), (320, 440)):
        trace([(x(tick), top), (x(tick), bottom)], "#dbdedd", 1)
    text(x(tick), 461, str(tick), 13, anchor="middle")


def grid(y, label):
    trace([(80, y), (892, y)], "#dbdedd", 1)
    text(69, y + 4, label, 13, anchor="end")


for i in range(1, 6):
    grid(79 + 37.5 * (i - 1), f"1e−{i}")
trace([(x(r["hz"]), 79 + 37.5 * (-1 - log10(r["re"]))) for r in sweep], ink, 1.5)
text(
    24, 262, "Absolute phase error vs. the numerical reference, degrees", 16, weight=700
)
for i, label in enumerate(
    ["Stop at 10 kHz", "Group above 10 kHz", "Group above 12 kHz"]
):
    left = 81 + i * 265
    trace([(left, 290), (left + 25, 290)], colors[i], 3)
    text(left + 34, 295, label, 14, colors[i], 700)
for j, label in enumerate(["100", "10", "1", "0.1", "0.01", "0.001"]):
    grid(320 + j * 24, label)
for name, color in zip(("cut_", "grouped_", "guard_"), colors, strict=True):
    trace(
        [
            (
                x(r["hz"]),
                320 + 24 * (2 - log10(max(0.001, abs(phase(r) - phase(r, name))))),
            )
            for r in sweep
        ],
        color,
        1.65,
    )
text(
    80,
    485,
    "Errors below 0.001° are shown at the lower limit. Hypothetical plate model.",
    13,
)
text(892, 485, "Frequency (Hz)", 13, anchor="end")
parts.extend(["</g>", "</svg>"])
(root / "bridge.svg").write_text("\n".join(parts) + "\n")
