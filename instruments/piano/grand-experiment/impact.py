"""Paired third-strike diagnostics. Only aggregate numeric measurements are kept."""

import concurrent.futures
import csv
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from motion import FULL, setting
from observe import render

cases = {
    "Full": "",
    "No2": "+zeroReturn=2",
    "No3": "+zeroReturn=3",
    "Stop": "+restWire",
    "Board": "+restBoard",
    "Felt": "+restFelt",
    "Fixed": "+reach=0",
    "Half": "+reach=0.5",
}


def power(a):
    return np.mean(a * a)


def db(a):
    return 10 * np.log10(max(a, 1e-30))


def slice_at(x, ms, a=0, b=35):
    return x[(ms + a) * 48 : (ms + b) * 48]


def metrics(a, b, g):
    t = 150 + g * 2
    y = slice_at(a, t)
    x = slice_at(b, t)
    r = x - y
    e = power(slice_at(b, 150))
    return {
        "delta": db(power(x) / power(y)),
        "cross": db(power(x) / (power(y) + power(r))),
        "y": db(power(y) / e),
        "r": db(power(r) / e),
        "cor": np.mean(y * r) / (power(y) * power(r)) ** 0.5,
        "first": db(e),
        "onset": db(power(x)) - db(power(slice_at(b, t, -38, -8))),
    }


def simulate(exe, tmp, k, g, model, n, short=True):
    args = model + "+probe+strikes=" + str(n) + ("+short" if short else "")
    stem = Path(tmp) / "out"
    cmd = [exe, stem.with_suffix(".tmp"), "48000", str(k), "R" + str(g), args, "0.70"]
    lines = subprocess.check_output(cmd, text=True).splitlines()
    pick = lambda tag: np.asarray(
        [list(map(float, x.split()[1:])) for x in lines if x.startswith(tag + " ")]
    )
    hit = pick("hit")
    launch = pick("launch")
    wire = pick("wire")
    assert len(hit) == len(launch) == (min(n, 3) if short else n)
    path = stem.with_suffix(".ports")
    data = np.fromfile(path, "<f4").reshape(-1, 18)
    if "+restBoard" in args:
        original = data.copy()
        data[: (150 + 2 * g - 8) * 48, :-1] = 0
        data.tofile(path)
    y = render(stem, pose="seat")
    if "+restBoard" in args:
        # Keep first-attack measurement from the unmodified prefix.
        original.tofile(path)
        y[: 48 * 210] = render(stem, pose="seat")[: 48 * 210]
    return y, data[:, -1:].astype(float), hit, launch, wire


def variant(spec):
    parts = [p for p in spec.split("+") if p]
    overrides = dict(p.split("=", 1) for p in parts if "=" in p)
    return "+".join([setting(FULL, **overrides)] + [p for p in parts if "=" not in p])


def trial(job):
    exe, k, g, n = job
    spec = cases.get(n, n)
    with tempfile.TemporaryDirectory() as tmp:
        a, d, *_ = simulate(exe, tmp, k, g, variant(spec), 2)
        b, e, h, l, w = simulate(exe, tmp, k, g, variant(spec), 9)
    y = metrics(a, b, g)
    z = metrics(a - d, b - e, g)
    u = w[w[:, 0] == 3]
    return dict(
        key=k,
        gap=g,
        model=n,
        **y,
        noDirect=z["delta"],
        h2time=h[1, 1],
        h3time=h[2, 1],
        h2mJ=1000 * h[1, -1],
        h3mJ=1000 * h[2, -1],
        height_mm=l[2, 1] * 1000,
        speed=l[2, 2],
        q_um=u[:, 2].mean() * 1e6,
        incident=u[:, 3].mean(),
        vertical_mJ=u[:, 4].sum() * 1000,
        lateral_mJ=u[:, 5].sum() * 1000,
    )


def dump(path, rows):
    with Path(path).open("x", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


if __name__ == "__main__":
    tasks = [
        (sys.argv[1], k, g, n)
        for k, g in [(67, 233), (67, 232), (67, 234), (68, 251)]
        for n in cases
    ]
    with concurrent.futures.ProcessPoolExecutor(4) as pool:
        rows = list(pool.map(trial, tasks))
    dump(sys.argv[2], rows)
    if len(sys.argv) > 3:
        jobs = [
            (sys.argv[1], 67, g, "+shift2=" + str(x))
            for g in (232, 233, 234)
            for x in (0, -0.45, -0.8, -1.2, 0.25)
        ]
        with concurrent.futures.ProcessPoolExecutor(4) as pool:
            rows = list(pool.map(trial, jobs))
            for row in rows:
                row["shift_mm"] = float(row.pop("model").split("=")[1])
            dump(sys.argv[3], rows)
