"""Localize discontinuities offline. Store numeric summaries, never waveforms."""

import csv
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

from measure import V, metrics, play, power


def atlas(path):
    g = np.loadtxt(path, delimiter=",", skiprows=1).reshape(len(V), 88, 5)
    assert np.array_equal(g[:, :, 0], np.tile(np.arange(21, 109), (len(V), 1)))
    assert np.array_equal(g[:, 0, 1], V)
    d = np.zeros_like(g[:, :, 2:])
    d[:, 1:-1] = g[:, 1:-1, 2:] - (g[:, :-2, 2:] + g[:, 2:, 2:]) * 0.5
    # Do not compare different partial definitions across the winding boundary.
    d[:, 26:28, 1] = 0
    return (
        np.stack(
            [
                np.interp(np.arange(128), V, c)
                for c in d.transpose(1, 2, 0).reshape(-1, len(V))
            ]
        )
        .reshape(88, 3, 128)
        .transpose(0, 2, 1)
    )


def read(i):
    return (
        np.fromfile(root / "cache" / f"{i}.bin", "<u4").reshape(-1, 4).astype(np.int64)
    )


def choose(i, count):
    events = read(i)
    n = events[events[:, 1] == 1]
    assert len(n) == count
    t, _, k, v = n.T
    delta = grid[k - 21, v]
    mag = abs(delta) / [1.5, 4, 1.75]
    # A quick release gives little evidence for a decay anomaly.
    stop = np.full(len(n), 0)
    for key in np.unique(k):
        releases = events[(events[:, 1] == 0) & (events[:, 2] == key), 0]
        at = k == key
        stop[at] = np.r_[releases, events[-1, 0]][
            np.searchsorted(releases, t[at], side="right")
        ]
    mag[stop - t < 23040, 2] = 0
    dense = t.searchsorted(t + 2880) - t.searchsorted(t - 1920)
    weights = (
        mag.max(1)
        * np.minimum(1, v / 70)
        * np.where(stop - t < 2400, 0.35, 1)
        / (1 + 0.3 * (dense - 1))
    )
    # Retain one well-exposed example per performance and separate exceptions.
    j = weights.argmax()
    m = mag[j].argmax()
    return [
        i,
        len(n),
        int((mag.max(1) >= 1).sum()),
        t[j],
        k[j],
        v[j],
        dense[j],
        m,
        delta[j, m],
        weights[j],
    ]


def compare(row, lead=4800):
    i, count, flag, t, k, v, near, m, d, w = row
    events = read(i)
    start = max(0, t - lead)
    end = t + (23040 if m == 2 else 5760)
    a, b = events[:, 0].searchsorted([start, end])
    piece = events[a:b].copy()
    piece[:, 0] -= start
    pedals = {}
    for _, op, _, val in events[:a][np.isin(events[:a, 1], [64, 66, 67, 120, 121])]:
        if op in (120, 121):
            pedals.clear()
        else:
            pedals[op] = val
    ev = [(0, op, 0, val) for op, val in pedals.items()] + piece.tolist()
    xs = [play(p, end - start, ev)[t - start :] for p in (root / "old", root / "post")]

    def metric(x):
        if m == 2:
            return metrics(x, k)[2]
        if m == 0:
            return power(x[720:5760])
        return metrics(np.pad(x, (0, 23040 - len(x))), k)[1]

    left, right = map(metric, xs)
    name = "C C# D D# E F F# G G# A A# B".split()[k % 12] + str(k // 12 - 1)
    kind = ["attack", "high", "tail"][m]
    return [
        i,
        count,
        flag,
        "%.5f" % (t / 48000),
        k,
        name,
        v,
        near,
        kind,
        *[
            round(float(x), 5)
            for x in (
                d,
                w,
                left,
                right,
                right - left,
                power(xs[1] - xs[0]) - power(xs[0]),
            )
        ],
    ]


if __name__ == "__main__":
    root = Path(sys.argv[1])
    grid = atlas(root / "grid.csv")
    jobs = {
        int(r["id"]): int(r["hits"])
        for r in csv.DictReader(open(Path(__file__).parent / "../corpus1754/scan.csv"))
    }
    assert sum(jobs.values()) == 6175716 and len(jobs) == 1161
    picks = [choose(i, n) for i, n in jobs.items()]
    print(len(picks), "pieces, candidates:", sum(r[2] for r in picks), flush=True)
    np.savetxt(root / "picks.csv", picks, delimiter=",")
    with ThreadPoolExecutor(3) as pool, open(root / "passages.csv", "w") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(
            "id hits candidates seconds midi key velocity nearby metric residual_db priority before_db after_db change_db difference_db".split()
        )
        for row in pool.map(compare, picks):
            writer.writerow(row)
            f.flush()
