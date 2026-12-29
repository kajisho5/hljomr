"""Single-note comparisons and simultaneous/independent chord tests. No PCM stored."""

import csv
import json
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

root = Path(__file__).resolve().parent
sys.path.insert(0, str(root.parent / "decay"))
from run import inspect


def render(rows):
    raw = subprocess.check_output(
        ["node", root / "render.cjs", wasm], input=json.dumps(rows).encode()
    )
    x = subprocess.check_output(["node", mic, "duet", "close"], input=raw)
    data = np.frombuffer(x, "<f4").reshape(len(rows), 57600, 2)
    assert np.isfinite(data).all()
    return data


def jobs(mode):
    if mode == "color":
        for i, notes in enumerate(
            [
                [(78, 76), (82, 76), (83, 115)],
                [(86, 115), (87, 76), (91, 38)],
                [(93, 38), (96, 76), (99, 115)],
                [(104, 115), (107, 76), (106, 76)],
            ]
        ):
            for j, (level, loss) in enumerate(
                [(0.55, 1), (0.78, 1), (1, 1), (1.35, 1), (1, 0.55), (1, 1.7)]
            ):
                for k, v in notes:
                    yield [1125 + i * 6 + j, k, v, 0.15, 0.18, level, loss]
    elif mode in ("ports", "retune"):
        for i, a in enumerate([0, 0.15, 0.35, 0.65]):
            for j, c in enumerate([0, 0.18, 0.35, 0.5, 0.72, 1.0]):
                for k, v in [
                    (57, 76),
                    (69, 115),
                    (78, 76),
                    (86, 115),
                    (91, 38),
                    (96, 76),
                ]:
                    yield [1101 + i * 6 + j, k, v, a, c, 1, 1]


def singles(rows):
    data = render(
        [[1200, 3 if mode == "ports" else 7, [k], v, g] for i, k, v, *g in rows]
    )
    for row, y in zip(rows, data):
        k = row[1]
        x = y[:, int(k >= 60)].astype(float)
        a = inspect(x, 48000, k)
        assert a
        f = 440 * 2 ** ((k - 69) / 12)

        def band(t, a=a, x=x, f=f):
            offset = round((a[9] + t) * 48)
            p = (
                abs(np.fft.rfft(x[offset : offset + 7680] * np.hanning(7680), 48000))
                ** 2
            )
            return round(
                10
                * np.log10(
                    p[round(2.5 * f) : 20000].sum()
                    / p[round(0.96 * f) : round(1.06 * f)].sum()
                ),
                4,
            )

        yield [*row, *a[:6], band(20), band(200), round(abs(x).max(), 7)]


def batch(rows):
    return list(singles(rows))


if __name__ == "__main__":
    mode, wasm, mic = sys.argv[1:]
    w = csv.writer(sys.stdout, lineterminator="\n")
    w.writerow(
        [
            "id",
            "key",
            "v",
            "agraffe",
            "capo",
            "level",
            "loss",
            "upper",
            "attack",
            "body",
            "late",
            "tail",
            "rms",
            "h20",
            "h200",
            "peak",
        ]
    )
    rows = list(jobs(mode))
    with ThreadPoolExecutor(3) as pool:
        for group in pool.map(
            batch, [rows[i : i + 12] for i in range(0, len(rows), 12)]
        ):
            w.writerows(group)
            sys.stdout.flush()
