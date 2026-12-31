"""External pulse sequence for causal decomposition. Never feed into the plugin."""

import concurrent.futures as cf
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from path_repeat import add, pairs
from path_study import dump, radiation, variant


def center(x):
    return np.arange(len(x)) @ x.sum(axis=1) / x.sum()


def move(x, delay):
    grid = np.arange(len(x))
    a = np.column_stack(
        [np.interp(grid - delay, grid, c, left=0.0, right=0.0) for c in x.T]
    )
    assert abs(center(a) - center(x) - delay) < 1e-7
    assert abs(a.sum() - x.sum()) < 1e-8
    return a


def run(job):
    exe, k, g, share = job
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "r"

        def render(pulses=None):
            opts = variant("") + "+probe+strikes=9"
            cmd = [
                exe,
                path.with_suffix(".tmp"),
                "48000",
                str(k),
                "R" + str(g),
                opts + ("+forces" if pulses is None else "+forced"),
                "0.7",
            ]
            if pulses is not None:
                pulses.astype("<f8").tofile(path)
                cmd.append(path)
            subprocess.check_output(cmd)
            return (
                np.fromfile(path.with_suffix(".ports"), "<f4")
                .reshape(-1, 18)
                .astype(float)
            )

        original = render()
        tab = path.with_suffix(".plate").read_bytes()
        f = np.fromfile(path.with_suffix(".forces"), "<f8").reshape(-1, 3, 3)[:, :, 0]
        template = f[7200:7776]
        out = []
        cases = (
            ("Sum", "Shares", "Equal", "OnlyShares")
            if share
            else ("Replay", "Same", "Time", "Impulse", "Both", "Shape")
        )
        for name in cases:
            pulses = np.zeros_like(f)
            for h in range(9):
                start = (150 + g * h) * 48
                x = f[start : start + 576]
                ratio = x.sum() / template.sum()
                delay = center(x) - center(template)
                if name == "Replay":
                    u = x
                if name == "Same":
                    u = template
                if name == "Time":
                    u = move(template, delay)
                if name == "Impulse":
                    u = template * ratio
                if name == "Both":
                    u = move(template, delay) * ratio
                if name == "Shape":
                    u = move(x, -delay) / ratio
                weights = template.sum(axis=0) / template.sum()
                actual = x.sum(axis=0) / x.sum()
                if name == "Sum":
                    u = x.sum(axis=1, keepdims=True) * weights
                if name == "Shares":
                    u = x.sum(axis=1, keepdims=True) * actual
                if name == "Equal":
                    u = np.repeat(x.sum(axis=1, keepdims=True) / 3, 3, axis=1)
                if name == "OnlyShares":
                    u = template.sum(axis=1, keepdims=True) * actual
                if share and h == 0:
                    u = x
                pulses[start : start + 576] = u
            a = render(pulses)
            if name == "Replay":
                assert np.array_equal(f, pulses)
                assert np.array_equal(a, original)
            y = radiation(a, tab).sum(axis=2)
            out.extend(add(y, name, "total", k, g))
    return out


if __name__ == "__main__":
    with cf.ProcessPoolExecutor(6) as pool:
        dump(
            sys.argv[2],
            [
                r
                for rows in pool.map(
                    run, [(sys.argv[1], k, g, "--share" in sys.argv) for k, g in pairs]
                )
                for r in rows
            ],
        )
