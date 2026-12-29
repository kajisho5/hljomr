"""Plot measured levels without smoothing across the late cancellations."""

from pathlib import Path


def plot(curves):
    svg = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="940" height="385" viewBox="0 0 940 385" role="img" aria-labelledby="title">',
        '<title id="title">F sharp 5, held at velocity 76. Sound level relative to the first window.</title>',
        '<rect width="940" height="385" fill="#faf9f5"/>',
        '<g font-family="sans-serif" font-size="15" fill="#233341">',
    ]

    def label(x, y, text, anchor="start", size=15):
        svg.append(
            f'<text x="{x}" y="{y}" font-size="{size}" text-anchor="{anchor}">{text}</text>'
        )

    def line(x, y, b, c, color="#d9dedb", width=1):
        svg.append(
            f'<path d="M{x} {y} L{b} {c}" stroke="{color}" stroke-width="{width}"/>'
        )

    label(30, 37, "F#5   /   held key   /   velocity 76", size=21)
    label(30, 76, "dB")
    label(897, 362, "s")
    for i in range(6):
        y = 82 + i * 50
        line(69, y, 889, y)
        label(56, y + 5, str(-i * 10), "end")
    for i in range(0, 21, 2):
        x = 69 + 41 * i
        label(x, 360, f"{(i + 1) / 10:.1f}", "middle")
        if i in (6, 18):
            line(x, 82, x, 332, "#c4ccc9")
    for j, (model, title, color) in enumerate(
        (
            ("ref", "Recording", "#263843"),
            ("1512", "1512", "#c06325"),
            ("1518", "1518", "#007d72"),
        )
    ):
        x = 505 + j * 153
        line(x, 31, x + 30, 31, color, 3)
        label(x + 38, 36, title)
        points = [
            (69 + i * 41, round(82 - 5 * v, 2))
            for i, v in enumerate(curves[model, 78, "held"])
        ]
        coords = " ".join(f"{x},{y}" for x, y in points)
        svg.append(
            f'<polyline points="{coords}" fill="none" stroke="{color}" stroke-width="3" stroke-linejoin="round"/>'
        )
        for i in (6, 18):
            x, y = points[i]
            svg.append(
                f'<circle cx="{x}" cy="{y}" r="5" fill="{color}" stroke="white"/>'
            )
    svg.append("</g></svg>")
    Path(__file__).with_name("comparison.svg").write_text("\n".join(svg) + "\n")
