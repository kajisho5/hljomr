"""Dimensioned scale diagram. Only the longitudinal distances are to scale."""

import csv
from math import isclose, pi
from pathlib import Path

root = Path(__file__).resolve().parent
with (root / "scale.csv").open() as f:
    keys = {
        int(r["key"]): {k: float(v) for k, v in r.items()} for r in csv.DictReader(f)
    }
assert list(keys) == list(range(21, 109))
assert sum(r["strings"] for r in keys.values()) == 226
for k, r in keys.items():
    length = r["length_mm"] / 1000
    freq = 440 * 2 ** ((k - 69) / 12)
    # Cross-check the inferred mass per length against the wire geometry.
    core = r["core_mm"] / 1000
    layers = int(r["wrap_layers"])
    mu = 7850 * pi * (core / 2) ** 2
    if layers:
        wire = (r["outer_mm"] / 1000 - core) / (2 * layers)
        wound = 1 - 2 * (0.017 + 0.009 * length) / length
        for j in range(layers):
            turn = pi * (core + (2 * j + 1) * wire)
            mu += (
                8960
                * pi
                * (wire / 2) ** 2
                * (1 + (turn / (wire / 0.97)) ** 2) ** 0.5
                * wound
            )
    assert isclose(mu, r["linear_g_m"] / 1000, rel_tol=0.0004)
    tension = (2 * length * freq) ** 2 * r["linear_g_m"] / 1000
    b = pi**3 * 2e11 * (r["core_mm"] / 1000) ** 4 / (64 * tension * length**2)
    assert isclose(tension, r["tension_N"], rel_tol=5e-6)
    assert isclose(b, r["B"], rel_tol=0.0003)
    x, w = r["nominal_strike_mm"], r["width_mm"]
    assert 0 < x - w / 2 < x + w / 2 < 1000 * length

ink, copper, blue = "#173449", "#ac4617", "#106c72"
svg = [
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 670" role="img" aria-labelledby="title">',
    '<title id="title">Grand piano scale, aligned speaking lengths and D6 string detail in millimetres</title>',
    '<rect width="1000" height="670" fill="#faf9f5"/>',
    '<g font-family="sans-serif" fill="#173449">',
]


def label(x, y, text, size=16, anchor="start", color=ink):
    svg.append(
        f'<text x="{x}" y="{y}" font-size="{size}" text-anchor="{anchor}" fill="{color}">{text}</text>'
    )


def line(x, y, u, v, c=ink, w=1):
    svg.append(
        f'<path d="M{x:g} {y:g}L{u:g} {v:g}" stroke="{c}" stroke-width="{w:g}"/>'
    )


def dim(x, u, y, t):
    line(x, y, u, y)
    for p in [x, u]:
        line(p - 4, y + 5, p + 4, y - 5)
    label((x + u) / 2, y - 9, t, 16, "middle")


label(44, 42, "01   Speaking lengths", 25)
label(950, 41, "88 keys   /   226 strings   /   nominal mm", 17, "end")
for n in range(0, 2001, 500):
    y = 346 - n * 0.127
    line(95, y, 950, y, "#ccd6d6")
    label(85, y + 5, n, 14, "end")
for k, r in keys.items():
    x = 105 + (k - 21) * 9.6
    for i in range(int(r["strings"])):
        p = x + 2.7 * (i - (r["strings"] - 1) / 2)
        line(
            p,
            346,
            p,
            346 - r["length_mm"] * 0.127,
            copper if r["wrap_layers"] else blue,
            1.6,
        )
    if k == 86:
        line(x, 329, x, 234)
        label(x, 224, "D6", 16, "middle")
    if k in (21, 36, 48, 60, 72, 84, 96, 108):
        label(x, 370, "A0" if k == 21 else "C" + str(k // 12 - 1), 15, "middle")
label(105, 80, "Wound", 16, color=copper)
label(390, 80, "Plain steel", 16, color=blue)
line(44, 394, 950, 394, "#ccd6d6")
r = keys[86]
label(44, 435, "02   D6   /   three strings", 25)
label(
    950,
    434,
    f"Ø {r['core_mm']:.4f} mm   /   {r['tension_N']:.2f} N per string",
    17,
    "end",
)
start, end = 116, 910
unit = (end - start) / r["length_mm"]
strike = start + unit * r["nominal_strike_mm"]
dim(start, end, 481, f"{r['length_mm']:.2f} mm")
for p in (start, end):
    line(p, 491, p, 566, ink, 6)
for y in (510, 529, 548):
    line(start, y, end, y, blue, unit * r["core_mm"])
line(strike, 496, strike, 561, copper, unit * r["width_mm"])
label(start - 10, 516, "Capo", 15, "end")
label(start - 10, 537, "bar", 15, "end")
label(end + 10, 534, "Bridge", 15)
dim(start, strike, 593, f"{r['nominal_strike_mm']:.2f}")
label(
    232,
    595,
    f"Nominal strike centre   /   contact width {r['width_mm']:.2f} mm",
    16,
    color=copper,
)
label(
    44,
    644,
    "Aligned at the front termination. Lateral spacing is schematic. No pin layout or manufacturing tolerances.",
    16,
)
(root / "scale.svg").write_text("\n".join([*svg, "</g></svg>", ""]))
