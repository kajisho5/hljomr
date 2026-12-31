"""Hold the realised force history fixed when testing the radiation map."""

import concurrent.futures as cf
import sys
import tempfile
from pathlib import Path

import numpy as np
from path_study import db, dump, fit, other, radiation, rows, simulate


def shot(task):
    exe, k, n = task
    with tempfile.TemporaryDirectory() as tmp:
        tab, ports, _, _ = simulate(exe, tmp, k, 76, n, 360)
        return k, n, tab, ports


def measure(y, k, j):
    x = y[7440:11040]
    theta = 2 * np.pi * 440 * 2 ** ((k - 69) / 12) * j * np.arange(len(x)) / 48000
    return (np.exp(-1j * theta) * np.hanning(len(x))) @ x


def series(exe, out):
    with cf.ProcessPoolExecutor(5) as pool:
        jobs = [(exe, k, n) for n in ["Full", "Sharp"] for k in fit + other]
        store = {(k, n): (tab, x) for k, n, tab, x in pool.map(shot, jobs)}
    ans = []
    controls = {}
    poses = [
        ("Direct", "seat", False, False),
        ("Lid", "seat", True, False),
        ("Floor", "seat", False, True),
        ("Seat", "seat", True, True),
        ("Player", "player", True, True),
        ("Pair", "pair", True, True),
        ("Bench", "bench", True, True),
    ]
    for key, pose, lid, floor in poses:
        for k in fit + other:
            tab, ports = store[k, "Full"]
            y = radiation(ports, tab, pose, lid, floor).sum(axis=2)
            if key in ["Direct", "Lid", "Floor", "Seat"]:
                controls[k, key] = y
            ans.extend(rows(k, 76, key, {"total": y}, 360))
    for obs in ["Sharp", "Full"]:
        for force in ["Full", "Sharp"]:
            for k in fit + other:
                tab = store[k, obs][0]
                x = store[k, force][1]
                y = radiation(x, tab).sum(axis=2)
                ans.extend(rows(k, 76, force + "Via" + obs, {"total": y}, 360))
    dump(out / "cross.csv", ans)
    check = []
    for k in fit + other:
        d, l, f, y = [controls[k, c] for c in ["Direct", "Lid", "Floor", "Seat"]]
        assert np.max(abs(l + f - d - y)) < 1e-8
        for j in (1, 2, 3):
            direct, top, bottom, s = [measure(x, k, j) for x in [d, l - d, f - d, y]]

            def norm(v):
                return float(np.vdot(v, v).real)

            check.append(
                {
                    "key": k,
                    "harmonic": j,
                    "images": db(norm(s) / norm(direct)),
                    "cross": db(norm(s) / sum(norm(z) for z in [direct, top, bottom])),
                    "lid": db(norm(top) / norm(direct)),
                    "floor": db(norm(bottom) / norm(direct)),
                }
            )
    dump(out / "images.csv", check)


if __name__ == "__main__":
    series(sys.argv[1], Path(sys.argv[2]))
