"""Recompute the crossed mechanical and radiation conditions."""

import shutil
import tempfile
from pathlib import Path
from run import o, solve, pressure, paths


def trial(key, event):
    with tempfile.TemporaryDirectory(dir=o) as temp:
        root = Path(temp)
        a = solve(root, "Motion", key, event)
        b = solve(root, "Full", key, event)
        for drive, board, name in [(a, b, "Radiation"), (b, a, "Mechanical")]:
            stem = root / name
            shutil.copyfile(drive.with_suffix(".ports"), stem.with_suffix(".ports"))
            shutil.copyfile(board.with_suffix(".plate"), stem.with_suffix(".plate"))
            pressure(stem, name, key, event)


if __name__ == "__main__":
    for key, event in paths:
        trial(key, event)
