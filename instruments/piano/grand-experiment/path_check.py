"""Rates, spatial integration and native 25-cell pressure consistency."""

import concurrent.futures as cf
import sys
import tempfile
from pathlib import Path

import numpy as np
from observe import render
from path_study import db, dump, energies, simulate
from scipy import signal


def job(task):
    exe, n, k, rate = task
    with tempfile.TemporaryDirectory() as tmp:
        _, _, _, work = simulate(exe, tmp, k, 115, n, 320, rate)
        stem = Path(tmp) / "shot"
        expected = (
            np.fromfile(stem.with_suffix(".tmp"), "<f4").astype(float).reshape(-1, 2)
        )
        if rate != 48000:
            expected = signal.resample_poly(expected, 1, rate // 48000, axis=0)
        control = render(stem, rate, "pair", 5)
        err = db(np.mean((expected - control) ** 2) / np.mean(expected**2))
        assert err < -100, err
        result = []
        for grid in [128, 192] if rate == 48000 else [128]:
            x = render(stem, rate, "seat", grid)
            result.append(
                dict(
                    key=k,
                    model=n,
                    rate=rate,
                    grid=grid,
                    nativeError=err,
                    work=work,
                    **energies(x[7440:11040], k),
                )
            )
        return result


if __name__ == "__main__":
    tasks = [
        (sys.argv[1], n, k, rate)
        for n in ["Full", "Angle", "BR_Angle"]
        for k in (67, 68, 70)
        for rate in (48000, 96000, 192000)
    ]
    with cf.ProcessPoolExecutor(3) as pool:
        dump(sys.argv[2], [r for a in pool.map(job, tasks) for r in a])
