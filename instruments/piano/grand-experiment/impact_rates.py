"""Rate dependence of the third-strike diagnostic. Native contact time in ms."""

import concurrent.futures
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from impact import dump, metrics, render, variant
from impact_study import brake, models


def examine(args):
    exe, k, g, n, p, rate = args
    with tempfile.TemporaryDirectory() as tmp:
        stem = Path(tmp) / "rate"

        def take(count):
            cmd = [
                exe,
                stem.with_suffix(".tmp"),
                str(rate),
                str(k),
                "R" + str(g),
                variant(p) + "+probe+short+strikes=" + str(count),
                "0.70",
            ]
            lines = subprocess.check_output(cmd, text=True).splitlines()
            h = np.array(
                [list(map(float, s.split()[1:])) for s in lines if s.startswith("hit ")]
            )
            return render(stem, rate=rate, pose="seat"), h

        a, _ = take(2)
        b, h = take(3)
        return dict(
            key=k,
            gap=g,
            model=n,
            rate=rate,
            **metrics(a, b, g),
            hit2ms=h[1, 1] * 1000 / rate,
            hit3ms=h[2, 1] * 1000 / rate,
            work3=h[2, -1] * 1000,
        )


if __name__ == "__main__":
    tasks = [
        (sys.argv[1], k, g, n, p, rate)
        for k, g in [(67, 233), (68, 251)]
        for n, p in {**models, **brake}.items()
        for rate in [48000, 96000, 192000]
    ]
    with concurrent.futures.ProcessPoolExecutor(4) as pool:
        dump(sys.argv[2], list(pool.map(examine, tasks)))
