"""Paired attacks. Shifted solo is a linear counterfactual, not a third-party model."""

import concurrent.futures as cf
import os
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from path_study import dump, energies, models, radiation, variant
from release_cases import label

pairs = [(64, 250), (67, 232), (67, 233), (67, 234), (68, 251), (70, 233)]


def add(y, model, source, k, g):
    result = []
    for i in range(9):
        t = 150 + i * g
        result.append(
            dict(
                key=k,
                gap=g,
                model=model,
                source=source,
                hit=i + 1,
                **energies(y[(t + 5) * 48 : (t + 80) * 48], k),
            )
        )
    return result


def linear(x, g):
    z = x.copy()
    for i in range(1, 9):
        p = i * g * 48
        z[p:] += x[:-p]
    return z


def task(job):
    exe, ref, old, k, g, n = job
    if n == "Pt":

        def read(path):
            return np.fromfile(path, "<f4").reshape(192000, 2).astype(float)

        y = read(Path(ref) / (label(k, g, 120, 120, 127, 9) + ".f32"))
        s = read(Path(old) / f"Pt-{k}-Solo.f32")
        d = read(Path(old) / "Pt-Empty.f32")
        return add(y, n, "total", k, g) + add(linear(s - d, g) + d, n, "linear", k, g)
    with tempfile.TemporaryDirectory() as tmp:
        spec, scale = models[n]
        stem = Path(tmp) / "r"

        def render(count):
            cmd = [
                exe,
                stem.with_suffix(".tmp"),
                "48000",
                str(k),
                "R" + str(g),
                variant(spec) + f"+probe+trace+strikes={count}",
                str(scale),
            ]
            if "+basis" in spec:
                cmd.append(Path(os.environ["GRAND_BASIS"]) / (n.split("_")[0] + ".bin"))
            subprocess.check_output(cmd)
            trace = (
                np.fromfile(stem.with_suffix(".trace"), "<f4")
                .reshape(-1, 8)
                .astype(float)
            )
            tab = stem.with_suffix(".plate").read_bytes()
            data = (
                np.fromfile(stem.with_suffix(".ports"), "<f4")
                .reshape(-1, 18)
                .astype(float)
            )
            return radiation(data, tab).sum(axis=2), trace

        y, t = render(9)
        a, _ = render(1)
        assert np.allclose(
            a[: (150 + g - 8) * 48], y[: (150 + g - 8) * 48], atol=1e-9, rtol=0
        )
        return (
            add(y, n, "total", k, g)
            + add(linear(a, g), n, "linear", k, g)
            + add(t[:, 2], n, "active", k, g)
            + add(t[:, 4], n, "bridge", k, g)
        )


if __name__ == "__main__":
    exe, ref, old, out, *names = sys.argv[1:]
    with cf.ProcessPoolExecutor(5) as pool:
        dump(
            out,
            [
                r
                for a in pool.map(
                    task, [(exe, ref, old, k, g, n) for n in names for k, g in pairs]
                )
                for r in a
            ],
        )
