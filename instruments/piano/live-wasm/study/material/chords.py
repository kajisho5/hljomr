"""Paired chord measurements. Compare the same keys and microphone geometry."""

import csv
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from search import grid

chords = [
    (86, 90, 93),
    (79, 83, 86),
    (74, 81, 86),
    (83, 86, 90),
    (84, 86, 91),
    (84, 88, 91),
]


def db(x):
    return 10 * np.log10(np.mean(x * x) + 1e-32)


def batch(args):
    model, v = args
    keys = sorted(set().union(*chords))
    groups = [(k,) for k in keys] + chords
    raw = grid.takes([[model, None, g, v, None] for g in groups])
    out = []
    for place in ("close", "raised", "under"):
        data = grid.pickup(raw, place).astype(float)
        singles = dict(zip(keys, data))
        for i, (g, x) in enumerate(zip(chords, data[len(keys) :])):
            total = sum(singles[k] for k in g)
            row = [
                1265 + 3 * i + [38, 76, 115].index(v),
                model,
                "+".join(map(str, g)),
                v,
                place,
            ]
            for t in [20, 200, 440, 880]:
                sl = slice(48 * t, 48 * (t + 160))
                spectrum = abs(np.fft.rfft(x[sl, 1] * np.hanning(7680), 48000)) ** 2
                row.extend(
                    np.round(
                        [
                            db(x[sl]),
                            db(x[sl] - total[sl]) - db(total[sl]),
                            10 * np.log10(spectrum[1150:1205].sum() + 1e-30),
                        ],
                        5,
                    )
                )
            out.append(row)
    return out


if __name__ == "__main__":
    grid.wasm, grid.mic = sys.argv[1:]
    w = csv.writer(sys.stdout, lineterminator="\n")
    w.writerow(
        ["id", "model", "keys", "v", "mic"]
        + [
            name + str(t)
            for t in [20, 200, 440, 880]
            for name in ["rms", "residual", "D6"]
        ]
    )
    with ThreadPoolExecutor(3) as pool:
        for group in pool.map(
            batch, [(m, v) for v in [38, 76, 115] for m in [1300, 1400]]
        ):
            w.writerows(group)
            sys.stdout.flush()
