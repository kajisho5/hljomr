"""Show recorded and modelled high-band ratios at the register boundary."""

from pathlib import Path


def draw(rows):
    svg = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="940" height="380" viewBox="0 0 940 380" role="img" aria-labelledby="title">',
        '<title id="title">Upper band energy relative to the lower band, 20 to 180 ms after onset, velocity 76</title>',
        '<rect width="940" height="380" fill="#faf9f5"/>',
        '<g font-family="sans-serif" font-size="15" fill="#253644">',
    ]

    def label(x, y, text, align="start", size=15):
        svg.append(
            f'<text x="{x}" y="{y}" font-size="{size}" text-anchor="{align}">{text}</text>'
        )

    label(27, 36, "Upper / lower band    ·    velocity 76", size=21)
    label(28, 78, "dB")
    svg.append('<rect x="359" y="82" width="230" height="240" fill="#e9ebe5"/>')
    for i in range(6):
        y = 82 + i * 48
        svg.append(f'<path d="M70 {y}H904" stroke="#d6dcda"/>')
        label(56, y + 5, str(-25 - 10 * i), "end")
    for i, n in enumerate(["E5", "F5", "F#5", "G5", "G#5", "A5", "A#5", "B5"]):
        label(80 + 114 * i, 350, n, "middle", 17)
    for j, (model, title, color) in enumerate(
        (
            ("ref", "Recording", "#263843"),
            ("1518", "1518", "#be5a1e"),
            ("1524", "1524", "#007d72"),
        )
    ):
        x = 495 + j * 155
        svg.append(f'<path d="M{x} 31h30" stroke="{color}" stroke-width="3"/>')
        label(x + 40, 36, title)
        points = [
            (80 + 114 * i, round(82 - (rows[model, 76 + i, 76]["high"] + 25) * 4.8, 2))
            for i in range(8)
        ]
        coords = " ".join(f"{x},{y}" for x, y in points)
        svg.append(
            f'<polyline points="{coords}" fill="none" stroke="{color}" stroke-width="3" stroke-linejoin="round"/>'
        )
        for x, y in points:
            svg.append(
                f'<circle cx="{x}" cy="{y}" r="5" fill="{color}" stroke="white"/>'
            )
    svg.append("</g></svg>")
    Path(__file__).with_name("boundary.svg").write_text("\n".join(svg) + "\n")
