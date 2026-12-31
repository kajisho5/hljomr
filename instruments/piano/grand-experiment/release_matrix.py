"""Reproduce the release screen. Paths must be new. Run from grand-experiment."""

import sys
from pathlib import Path

from impact import dump
from release_cases import cases, challenge, fit
from release_study import bracket, elastic, main, rebound, reference


def sweep(exe, out):
    core = list(cases())
    focal = [c for c in core if c[:2] in fit]
    primary = [c for c in core if c[2] == c[3] == 120 and c[-1] == 127]
    for name, models, rows, short in [
        ("full", ["Full"], core, False),
        ("med", ["Med"], focal, True),
        (
            "pilot",
            ["Pad", "Jack", "Light", "Fast"],
            [c for c in focal if c[-1] == 127 and c[2] == c[3]],
            True,
        ),
        ("lift", ["Lift", "Both"], [c for c in core if c[-1] != 127], False),
        ("pad", ["Pad"], core, False),
        (
            "elastic",
            list(elastic),
            [c for c in focal if c[2] == c[3] and c[2] in (120, c[1] - 20, c[1] - 8)],
            True,
        ),
        ("stable", ["Steady"], core, False),
        ("challenge", ["Full", "Steady", "Pad"], list(challenge()), False),
        ("rebound", list(rebound), primary, False),
        ("bracket", list(bracket), primary, False),
        ("late", ["Drive", "Pivot90"], list(challenge()), False),
        ("pedals", ["Drive", "Pivot90"], [c for c in core if c[-1] != 127], False),
    ]:
        main(exe, out / (name + ".csv"), models, rows, short)


if __name__ == "__main__":
    exe, path = sys.argv[1:3]
    out = Path(path)
    if exe == "Pt":
        base = Path(sys.argv[3])
        for group, folder, retry, conds in [
            ("pt", "ref", "rep1/ref", cases()),
            ("ptcheck", "extra/ref", "repeatB/ref", challenge()),
        ]:
            dump(
                out / (group + ".csv"),
                [reference(base / folder, c, base / retry) for c in conds],
            )
    else:
        out.mkdir()
        sweep(exe, out)
