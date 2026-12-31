"""Track upper partials around the nominal contact node."""

import concurrent.futures as cf
import sys
import tempfile

import numpy as np
from path_study import db, dump, hz0, radiation, simulate


def task(job):
    exe, k, n = job
    with tempfile.TemporaryDirectory() as tmp:
        plate, x, tr, _ = simulate(exe, tmp, k, 115, n, 310)
        y = radiation(x, plate).sum(axis=2)
    out = []
    for stage, src in [
        ("pulse", tr[:, 0]),
        ("strike", tr[:, 13:16]),
        ("arrival", tr[:, 1]),
        ("bridge", tr[:, 4]),
        ("board", tr[:, 8]),
        ("total", y),
    ]:
        f = hz0(k)
        if stage == "pulse":
            a = src[7200:7776]
            p = (
                abs(
                    np.exp(
                        -2j
                        * np.pi
                        * f
                        * np.arange(1, 13)[:, None]
                        * np.arange(len(a))
                        / 48000
                    )
                    @ a
                )
                ** 2
            )
        else:
            a = src[7440:11040].reshape(3600, -1)
            power = np.mean(
                abs(np.fft.rfft(np.hanning(3600)[:, None] * a, n=8192, axis=0)) ** 2,
                axis=1,
            )
            hz = np.fft.rfftfreq(8192, 1 / 48000)
            p = [
                power[abs(hz - i * f) < max(30, i * f * 0.015)].sum()
                for i in range(1, 13)
            ]
        out.append(
            dict(
                model=n,
                key=k,
                stage=stage,
                **{f"r{i}": db(val / p[0]) for i, val in enumerate(p[1:], 2)},
            )
        )
    return out


if __name__ == "__main__":
    jobs = [
        (sys.argv[1], k, n)
        for n in ("Full", "Near", "Inset", "Hard", "Sharp", "Angle")
        for k in (67, 68, 70)
    ]
    with cf.ProcessPoolExecutor(4) as pool:
        dump(sys.argv[2], [r for rows in pool.map(task, jobs) for r in rows])
