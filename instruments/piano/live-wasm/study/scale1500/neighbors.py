"""E1 relative to D#1/F1 on the same close left microphone."""

import csv
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "decay"))
import run

run.wasm, run.capsule = sys.argv[1:]
writer = csv.writer(sys.stdout, lineterminator="\n")
writer.writerow(["model", "v", "Dsharp1", "E1", "F1", "gap_db"])
for model in ("1400", "1410", "1500"):
    for v in (38, 76, 115):
        rows = [[0, k, v, 1, 1, 1, -1] for k in (27, 28, 29)]
        x = run.capture((model, 450, rows))[:, 2400:38400, 0].astype(float)
        a, b, c = 10 * np.log10(np.mean(x * x, axis=1))
        writer.writerow([model, v, *np.round([a, b, c, b - (a + c) / 2], 4)])
