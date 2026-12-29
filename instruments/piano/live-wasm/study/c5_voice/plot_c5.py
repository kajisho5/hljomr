"""C5. One strike, two different views of the same comparison."""

from pathlib import Path

from report import read, times


def draw():
    def c5(file):
        return {
            r["model"]: r
            for r in read(file)
            if r["key"] == "72" and r["v"] == "76" and r.get("start_ms", "20") == "20"
        }

    env = c5("envelopes.csv") | c5("../c5_voice/candidate.csv")
    partials = c5("../c5_voice/partials.csv")
    cases = [
        ("ref", "Recording", "#183747"),
        ("1500", "Model 1500", "#b64b21"),
        ("1512", "Model 1512", "#007468"),
    ]
    svg = [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 940 430" role="img" aria-labelledby="title">',
        '<title id="title">C5 at velocity 76. Fundamental over time and partial levels relative to the fundamental.</title>',
        '<rect width="940" height="430" fill="#faf9f5" rx="10"/>',
        '<g font-family="Arial, sans-serif">',
    ]

    def text(x, y, label, size=14, color="#183747", anchor="start", weight=400):
        svg.append(
            f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" text-anchor="{anchor}" fill="{color}">{label}</text>'
        )

    def line(points, color="#d3d8d7", width=1):
        path = " ".join(f"{x:.2f},{y:.2f}" for x, y in points)
        svg.append(
            f'<polyline points="{path}" stroke="{color}" fill="none" stroke-width="{width}"/>'
        )

    text(24, 37, "C5   /   Medium strike", 24, weight=700)
    text(24, 85, "Fundamental over time", 18, weight=700)
    text(488, 85, "Partial levels at 20–180 ms", 18, weight=700)
    for left, step, xlabel, unit in [
        (64, 10, "Seconds from onset", "dB relative to 100 ms"),
        (526, 20, "Partial number", "dB relative to fundamental"),
    ]:
        text(left, 111, unit)
        for j in range(6):
            y = 136 + j * 43
            line([(left, y), (left + 380, y)])
            text(left - 9, y + 5, -step * j, anchor="end")
        text(left + 190, 408, xlabel, anchor="middle")
    for t in (100, 500, 1000, 1500, 2000):
        text(64 + (t - 100) * 0.19, 377, t / 1000, anchor="middle")
    for j in range(2, 9):
        text(551 + 55 * (j - 2), 377, j, anchor="middle")
    for i, (m, name, color) in enumerate(cases):
        x = 463 + 152 * i
        line([(x, 32), (x + 25, 32)], color, 3)
        text(x + 32, 37, name, 15, color, weight=700)
        curve = [
            (64 + (t - 100) * 0.19, 136 - 4.3 * float(env[m][f"t{t}"])) for t in times
        ]
        assert all(136 <= y <= 351 for x, y in curve)
        line(curve, color, 2.5)
        for j in range(2, 9):
            val = float(partials[m][f"h{j}"])
            assert -100 <= val <= 0
            x = 551 + 55 * (j - 2) + 10 * (i - 1)
            line([(x, 136), (x, 136 - 2.15 * val)], color, 8)
    svg.extend(["</g>", "</svg>"])
    Path(__file__).with_name("comparison.svg").write_text("\n".join(svg) + "\n")
