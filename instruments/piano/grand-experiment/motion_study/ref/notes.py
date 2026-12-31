"""Supplemental synthetic probes originally recorded in earlier trials."""

from host import taps, play, w
import sys

cases = {}
for k, v in [
    (k, 76)
    for k in (
        68,
        60,
        55,
        57,
        62,
        64,
        65,
        67,
        69,
        70,
        71,
        72,
        76,
        56,
        58,
        59,
        61,
        63,
        66,
        73,
        74,
        49,
        51,
        53,
        54,
        75,
        77,
        78,
        80,
    )
] + [(k, v) for k in (68, 60) for v in (38, 115)]:
    cases[f"{k}-{v}"] = (taps(0.15, k, v, 5.0, 64), 6.0)
for tag, key, gap, ped, vel in [
    ("Repeat", 68, 0.251, 127, [76] * 9),
    ("Touch", 60, 0.330, 64, [115, 38, 38, 38, 76, 115, 38, 38, 38]),
]:
    z = [(0, (176, 64, ped))]
    for i, v in enumerate(vel):
        z += taps(0.15 + i * gap, key, v, 0.12, 64)
    z.append((3.22, (176, 64, 0)))
    cases[tag] = (z, 4.0)
cases["Scatter"] = (
    sum(
        [
            taps(t, 68, 76, 0.12)
            for t in [0.15, 0.401, 0.649, 0.912, 1.148, 1.414, 1.671, 1.92, 2.155]
        ],
        [],
    ),
    6.0,
)
z = [(0, (176, 64, 127))]
for k, v in zip([48, 55, 60, 64, 67], [76, 68, 65, 70, 76]):
    z += taps(0.15, k, v, 0.7)
z += taps(1.14, 68, 76, 0.46) + [(3.7, (176, 64, 0))]
cases["Chord"] = (sorted(z, key=lambda a: a[0]), 6.0)
cases["Lift"] = ([(0, (176, 64, 0))] + taps(0.15, 60, 76, 0.35), 6.0)
cases["Open"] = (
    [(0, (176, 64, 127))] + taps(0.15, 60, 76, 0.35) + [(3.7, (176, 64, 0))],
    6.0,
)

if __name__ == "__main__":
    config = None
    for tag in sys.argv[1:] or cases:
        z, duration = cases[tag]
        prefix = {
            "Touch": 60,
            "Repeat": 68,
            "Scatter": 68,
            "Chord": 68,
            "Open": 60,
            "Lift": 60,
        }
        name = f"{prefix[tag]}-{tag}" if tag in prefix else tag
        path = w / f"Pt-{name}.f32"
        if path.exists():
            raise FileExistsError(path)
        x, lat, stamp = play("Pt", z, duration, tag)
        if config is None:
            config = stamp
        assert lat == 0 and stamp == config
        with path.open("xb") as out:
            x.tofile(out)
        print(name)
