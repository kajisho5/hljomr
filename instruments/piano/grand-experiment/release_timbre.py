"""Repeated-attack spectral variation and a control without lever motion."""

import concurrent.futures as cf
import sys
import tempfile
from pathlib import Path

import numpy as np
from impact import db, dump, power, simulate, slice_at, variant
from release_cases import cases, label
from release_study import models

models["Static"] = "+check=0+lever=0+carry=0"


def study(job):
    exe, ref, c = job
    k, g, f, s, p = c
    rows = []

    def add(x, n, h=None, l=None):
        for i in range(9):
            t = 150 + i * g
            window = slice_at(x, t, 5, 80)
            f0 = 440 * 2 ** ((k - 69) / 12)
            spectrum = (
                np.abs(
                    np.fft.rfft(
                        window * np.hanning(len(window))[:, None], n=8192, axis=0
                    )
                )
                ** 2
            )
            y = spectrum.sum(axis=1)
            hz = np.fft.rfftfreq(8192, 1 / 48000)

            def harm(j, y=y, hz=hz, f0=f0):
                return db(y[abs(hz - j * f0) < max(30, 0.015 * j * f0)].sum() / y.sum())

            rows.append(
                {
                    "key": k,
                    "gap": g,
                    "gate": f,
                    "pedal": p,
                    "model": n,
                    "hit": i + 1,
                    "level": db(power(window)),
                    "H1": harm(1),
                    "H2": harm(2),
                    "H3": harm(3),
                    "upper": db(y[hz >= 3000].sum() / y.sum()),
                    "centroid": hz @ y / y.sum(),
                    "work": "" if h is None else 1000 * h[i, -1],
                    "contact": "" if h is None else h[i, 1],
                    "height": "" if l is None else l[i, 1] * 1000,
                    "velocity": "" if l is None else l[i, 2],
                }
            )

    if ref != "-":
        path = Path(ref) / (label(*c, 9) + ".f32")
        add(np.fromfile(path, "<f4").reshape(192000, 2).astype(float), "Pt")
    with tempfile.TemporaryDirectory() as tmp:
        for name in ["Full", "Static", "Pad", "Steady"]:
            spec = variant(models[name] + f"+gates+gate1={f}+gate2={s}+cc64={p}")
            x, _, h, l, _ = simulate(exe, tmp, k, g, spec, 9, False)
            add(x, name, h, l)
    return rows


if __name__ == "__main__":
    exe, ref, out = sys.argv[1:]
    jobs = [(exe, ref, c) for c in cases() if c[2] == c[3] == 120 and c[-1] == 127]
    with cf.ProcessPoolExecutor(3) as pool:
        dump(out, [r for a in pool.map(study, jobs) for r in a])
