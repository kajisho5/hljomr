"""Release build. Recheck the selected setting, then test soft and loud releases."""

import csv
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from trials import grid, measure, pickup, setup


def test(arg):
    keys, v = arg
    jobs = [[i, keys, v, 300] for i in [1401, 1410]]
    a, b = pickup(jobs).astype(float)

    def rms(x):
        return np.sqrt(np.mean(x**2))

    def db(x):
        return 20 * np.log10(max(x, 1e-12))

    if 28 not in keys:
        assert np.array_equal(a, b)
    else:
        assert not np.array_equal(a, b)
    gain = rms(a[:38400]) / rms(b[:38400])
    b *= gain
    return [
        "+".join(map(str, keys)),
        v,
        *np.round(
            [
                db(gain),
                db(rms(b - a) / rms(a)),
                *[
                    db(rms(b[i:j]) / rms(a[i:j]))
                    for i, j in ((38400, 43200), (43200, 62400), (62400, 96000))
                ],
            ],
            6,
        ),
    ]


if __name__ == "__main__":
    grid.wasm, mic = sys.argv[1:]
    from trials import root

    with tempfile.TemporaryDirectory() as temp, ThreadPoolExecutor(2) as pool:
        setup(mic, temp)
        with (root / "release.csv").open("w") as f:
            w = csv.writer(f, lineterminator="\n")
            w.writerow(
                [
                    "keys",
                    "velocity",
                    "gain_db",
                    "residual_db",
                    "release0_100",
                    "release100_500",
                    "release500_1200",
                ]
            )
            for row in pool.map(
                test,
                [
                    (keys, v)
                    for keys in [[28], [28, 32, 35], [86, 90, 93], [27], [29]]
                    for v in [38, 115]
                ],
            ):
                w.writerow(row)
        with (root / "candidate.csv").open("w") as f:
            w = csv.writer(f, lineterminator="\n")
            w.writerow(next(csv.reader((root / "observations.csv").open())))
            for row in measure([[1410, [28], v, None] for v in (38, 115, 76)]):
                w.writerow([*row, "", ""])
