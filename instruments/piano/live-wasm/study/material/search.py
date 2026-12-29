"""Modal tuning sweep using the same right microphone and decay windows as 1300."""

import csv
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

root = Path(__file__).resolve().parent
sys.path.insert(0, str(root.parent / "phase"))
import grid
from band import extract


def block(rows):
    raw = grid.takes([[1200, None, [86], v, g] for i, v, *g in rows])
    out = []
    for r, y in zip(rows, grid.pickup(raw)):
        x = y[:, 1].astype(float)
        a = grid.inspect(x, 48000, 86)
        h = list(extract(x, 48000, a[9]))
        out.append([*r, *a[:6], *grid.measure(x), *[z[4] for z in h]])
    return out


def jobs(mode, params):
    if mode == "base":
        for i, x in enumerate([1.48, 1.62, 1.76, 1.9, 2.04, 2.25]):
            for j, d in enumerate([0.48, 0.68, 0.84, 1.0, 1.16]):
                yield 1337 + i * 5 + j, [x, d, 1.35, 1.0]
    elif mode == "upper":
        for i, x in enumerate([0.65, 1.1, 1.55, 1.95]):
            for j, d in enumerate([0.52, 0.75, 1.0, 1.25]):
                yield 1367 + i * 4 + j, [*params, x, d]
    else:
        raise ValueError(mode)


if __name__ == "__main__":
    mode, grid.wasm, grid.mic, *first = sys.argv[1:]
    rows = [
        [i, v, *g]
        for i, g in jobs(mode, list(map(float, first)))
        for v in [38, 76, 115]
    ]
    w = csv.writer(sys.stdout, lineterminator="\n")
    w.writerow(
        [
            "id",
            "v",
            "width1",
            "loss1",
            "width2",
            "loss2",
            "upper",
            "attack",
            "body",
            "late",
            "tail",
            "rms",
        ]
        + grid.cols
        + ["second" + str(t) for t in [20, 100, 200, 320, 440, 880]]
    )
    with ThreadPoolExecutor(3) as pool:
        for part in pool.map(block, [rows[i : i + 9] for i in range(0, len(rows), 9)]):
            w.writerows(part)
            sys.stdout.flush()
