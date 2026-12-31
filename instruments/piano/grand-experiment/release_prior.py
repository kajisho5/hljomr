"""An independent regression set using EXP-PNO-1863 reference pairs."""

import sys
from pathlib import Path

import numpy as np
from impact import dump
from impact_study import extra, fit, test
from release_cases import cases
from release_study import main, observe


def remaining():
    current = set(cases())
    return [
        (k, g, 120, 120, 127)
        for k, g in fit + test + extra
        if (k, g, 120, 120, 127) not in current
    ]


def ref_pair(path, c):
    k, g = c[:2]

    def read(name):
        return (
            np.fromfile(path / f"Pt-{k}-{name}{g}.f32", "<f4")
            .reshape(192000, 2)
            .astype(float)
        )

    return observe(c, "Pt", read("Two"), read("R"))


if __name__ == "__main__":
    exe, ref, out = sys.argv[1:]
    out = Path(out)
    conditions = remaining()
    assert len(conditions) == 23
    if ref != "-":
        dump(out / "priorpt.csv", [ref_pair(Path(ref), c) for c in conditions])
    main(exe, out / "prior.csv", ["Full", "Drive"], conditions, False, 6)
