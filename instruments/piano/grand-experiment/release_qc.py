"""Audit comparable prefixes before using an omitted-strike pair."""

import sys
from pathlib import Path

import numpy as np
from impact import dump, metrics
from release_cases import cases, challenge, label


def diagnostics(root, c):
    a, b = [
        np.fromfile(Path(root) / (label(*c, n) + ".f32"), "<f4")
        .reshape(192000, 2)
        .astype(float)
        for n in (2, 9)
    ]
    t = (150 + 2 * c[1]) * 48
    e = abs(a - b)
    return {
        "condition": label(*c, 9),
        "firstDifference_ms": (np.flatnonzero(e.max(axis=1))[0] - t) / 48,
        "preMax": e[: t - 480].max(),
        "delta": metrics(a, b, c[1])["delta"],
    }


def check(roots):
    rows = []
    for cond, paths in roots:
        for name, path in paths:
            rows.append(dict(source=name, **diagnostics(path, cond)))
    return rows


if __name__ == "__main__":
    base = Path(sys.argv[1])
    # Each optional repeat has a separate local directory. Do not overwrite the first pair.
    out = Path(sys.argv[2])
    jobs = []
    for c in list(cases()) + list(challenge()):
        paths = [("initial", base / ("extra/ref" if len(c) > 5 else "ref"))]
        for tag in ["rep1", "rep2", "rep3", "repeatB"]:
            path = base / tag / "ref"
            if (path / (label(*c, 9) + ".f32")).exists():
                paths.append((tag, path))
        jobs.append((c, paths))
    dump(out, check(jobs))
