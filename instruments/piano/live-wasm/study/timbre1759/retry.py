"""Recheck counterexamples with 20 times as much leading context."""

import csv
import sys
from pathlib import Path

import numpy as np

import audit as a

a.root = root = Path(sys.argv[1])
rows = list(csv.DictReader((root / "passages.csv").open()))
picks = np.loadtxt(root / "picks.csv", delimiter=",")
with (root / "recheck.csv").open("w") as f:
    w = csv.writer(f, lineterminator="\n")
    w.writerow(rows[0].keys())
    for r, pick in zip(rows, picks, strict=True):
        if float(r["change_db"]) * np.sign(float(r["residual_db"])) > 0.25 or int(
            r["id"]
        ) in [215, 509, 584, 630, 744]:
            w.writerow(a.compare([int(x) for x in pick[:8]] + list(pick[8:]), 96000))
            f.flush()
