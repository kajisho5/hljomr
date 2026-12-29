"""Extend 1261 to 880 ms. Compare absolute H2 relative to the initial fundamental."""

import csv
import sys
from concurrent.futures import ThreadPoolExecutor

import grid
from band import extract


def batch(d):
    rows = [
        [1200, None, [86], v, [2.15, 1.1, x, d]]
        for x in [1.0, 1.35, 1.5]
        for v in [38, 76, 115]
    ]
    data = grid.pickup(grid.takes(rows))
    out = []
    for (_, _, _, v, p), y in zip(rows, data):
        x = y[:, 1].astype(float)
        for row in extract(x, 48000, grid.inspect(x, 48000, 86)[9]):
            out.append([1261, *p, v, *row])
    return out


if __name__ == "__main__":
    grid.wasm, grid.mic = sys.argv[1:]
    w = csv.writer(sys.stdout, lineterminator="\n")
    w.writerow(
        [
            "id",
            "width1",
            "loss1",
            "width2",
            "loss2",
            "v",
            "ms",
            "peak1_hz",
            "peak2_hz",
            "first_db",
            "second_db",
            "second_ratio",
            "upper_ratio",
        ]
    )
    with ThreadPoolExecutor(3) as pool:
        for group in pool.map(batch, [0.35, 0.62, 0.8, 1.0, 1.25, 1.5]):
            w.writerows(group)
            sys.stdout.flush()
