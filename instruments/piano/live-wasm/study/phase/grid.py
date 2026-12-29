"""Isolated, held D6. Preserve common windows with the reference recordings."""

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


def takes(rows, trace=False):
    raw = subprocess.check_output(
        ["node", root / "render.cjs", wasm] + (["--trace"] if trace else []),
        input=json.dumps(rows).encode(),
    )
    return np.frombuffer(raw, "<f4").reshape(len(rows), 57600, -1)


def pickup(x, place="close"):
    data = subprocess.check_output(
        ["node", mic, "duet", place], input=x.astype("<f4").tobytes()
    )
    y = np.frombuffer(data, "<f4").reshape(len(x), x.shape[1], 2)
    assert np.isfinite(y).all()
    return y


times = [20, 100, 200, 320, 440, 560, 680, 800, 880, 1000]
cols = ["f" + str(t) for t in times[1:]] + ["u" + str(t) for t in times[:5]]


def measure(x):
    x = x.astype(float)
    a = inspect(x, 48000, 86)
    starts = np.rint((np.array(times) + a[9]) * 48).astype(int)
    y = x[starts[:, None] + np.arange(7680)]
    p = abs(np.fft.rfft(y * np.hanning(7680), 48000)) ** 2
    f = 440 * 2 ** (17 / 12)

    def power(lo, hi):
        return 10 * np.log10(p[:, round(lo) : round(hi)].sum(1))

    base = power(0.96 * f, 1.06 * f)
    return np.round(np.r_[base[1:] - base[0], (power(1.5 * f, 20000) - base)[:5]], 4)


def block(rows):
    x = takes([[1200, None, [86], v, g] for i, v, *g in rows])
    return [[*r, *measure(y[:, 1])] for r, y in zip(rows, pickup(x))]


def jobs(mode, first):
    if mode == "fundamental":
        for i, width in enumerate([0.5, 0.8, 1.0, 1.25, 1.55, 2.0]):
            for j, d in enumerate([0.42, 0.7, 1.0, 1.4, 1.9]):
                yield 1219 + i * 5 + j, [width, d, 1.0, 1.0]
    elif mode == "second":
        for i, width in enumerate([0.25, 0.65, 1.0, 1.5]):
            for j, d in enumerate([0.15, 0.48, 1.0, 1.6]):
                yield 1249 + i * 4 + j, [*first, width, d]
    elif mode == "refine":
        for i, width in enumerate([1.9, 2.0, 2.15, 2.3, 2.45]):
            for j, d in enumerate([0.25, 0.42, 0.6]):
                yield 1261, [width, d, 1.5, 0.15]
    else:
        raise ValueError(mode)


if __name__ == "__main__":
    mode, wasm, mic, *first = sys.argv[1:]
    rows = [
        [i, v, *g]
        for i, g in jobs(mode, list(map(float, first)))
        for v in [38, 76, 115]
    ]
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(["id", "v", "width1", "loss1", "width2", "loss2", *cols])
    with ThreadPoolExecutor(3) as pool:
        for batch in pool.map(block, [rows[i : i + 9] for i in range(0, len(rows), 9)]):
            out.writerows(batch)
            sys.stdout.flush()
