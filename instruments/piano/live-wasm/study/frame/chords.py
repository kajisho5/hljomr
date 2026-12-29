"""Difference between coupled output and independent, time-aligned takes."""

import csv
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np
import study

chords = [
    (48, 55, 64),
    (57, 60, 64),
    (60, 64, 67),
    (69, 73, 76),
    (72, 76, 79),
    (76, 77, 83),
    (78, 82, 85),
    (86, 90, 93),
]


def rms(x):
    return np.sqrt(np.mean(x * x))


def db(x):
    return round(20 * np.log10(x), 5)


def test(job):
    model, mask, v = job
    keys = sorted(set().union(*chords))
    groups = [(k,) for k in keys] + chords
    y = study.render([[model, mask, g, v, None] for g in groups]).astype(float)
    singles = dict(zip(keys, y))
    rows = []
    for i, (g, x) in enumerate(zip(chords, y[len(keys) :])):
        total = sum(singles[k] for k in g)
        row = [
            1149 + 3 * i + [38, 76, 115].index(v),
            model,
            mask,
            "+".join(map(str, g)),
            v,
        ]
        for a, b in [(20, 180), (880, 1040)]:
            m = slice(a * 48, b * 48)
            row.extend([db(rms(x[m])), db(rms(x[m] - total[m]) / rms(total[m]))])
        rows.append([*row, round(abs(x).max(), 7)])
    return rows


if __name__ == "__main__":
    study.wasm, study.mic = sys.argv[1:]
    w = csv.writer(sys.stdout, lineterminator="\n")
    w.writerow(
        [
            "id",
            "model",
            "mask",
            "keys",
            "v",
            "attack",
            "residual_attack",
            "late",
            "residual_late",
            "peak",
        ]
    )
    with ThreadPoolExecutor(3) as pool:
        for group in pool.map(
            test,
            [
                (m, g, v)
                for v in [38, 76, 115]
                for m, g in [(1100, 0), (1200, 4), (1200, 7)]
            ],
        ):
            w.writerows(group)
