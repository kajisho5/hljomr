"""Check native integration rates and compare to the unmodified gate pattern."""

import concurrent.futures as cf
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from impact import dump, metrics, variant
from observe import render
from release_study import models


def job(task):
    exe, k, g, m, rate = task
    with tempfile.TemporaryDirectory() as tmp:
        stem = Path(tmp) / "tmp"

        def play(model):
            lines = subprocess.check_output(
                [
                    exe,
                    stem.with_suffix(".tmp"),
                    str(rate),
                    str(k),
                    "R" + str(g),
                    model,
                    "0.70",
                ],
                text=True,
            )
            h = np.array(
                [
                    list(map(float, s.split()[1:]))
                    for s in lines.splitlines()
                    if s.startswith("hit ")
                ]
            )
            return render(stem, rate=rate, pose="seat"), h

        args = (
            variant(models[m])
            + "+gates+gate1=120+gate2=120+cc64=127+probe+short+strikes="
        )
        a, _ = play(args + "2")
        b, h = play(args + "3")
        baseline = ""
        if m == "Full" and rate == 48000:
            plain, _ = play(variant(""))
            probe, _ = play(args.replace("+short", "") + "9")
            baseline = np.max(abs(plain - probe))
            assert baseline == 0
        return dict(
            key=k,
            gap=g,
            model=m,
            rate=rate,
            **metrics(a, b, g),
            hit3ms=h[2, 1] * 1000 / rate,
            work3=h[2, -1] * 1000,
            gateError=baseline,
        )


if __name__ == "__main__":
    tasks = [
        (sys.argv[1], k, g, m, rate)
        for k, g in [(67, 233), (68, 251)]
        for m in ["Full", "Drive", "Pivot90", "Steady", "Pad"]
        for rate in (48000, 96000, 192000)
    ]
    with cf.ProcessPoolExecutor(4) as pool:
        dump(sys.argv[2], list(pool.map(job, tasks)))
