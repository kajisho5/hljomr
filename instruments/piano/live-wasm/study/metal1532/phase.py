"""Shift each repeat by a fraction of the fundamental period."""

import csv
import json
import subprocess
import sys
from pathlib import Path

import numpy as np

wasm, capsule = sys.argv[1:]
writer = csv.writer(sys.stdout, lineterminator="\n")
writer.writerow(["key", "extra_frames", "first_db", "fourth_db", "change_db"])
for k in [87, 99]:
    hz = 440 * 2 ** ((k - 69) / 12)
    grid = [round(48000 / hz * j / 8) for j in range(9)]
    params = [[k, 72, 180, "normal", n] for n in grid]
    raw = subprocess.check_output(
        ["node", Path(__file__).with_name("strike.cjs"), wasm],
        input=json.dumps(params).encode(),
    )
    wet = subprocess.check_output(["node", capsule, "duet", "close"], input=raw)
    takes = np.frombuffer(wet, "<f4").reshape(len(params), 57600, 2).astype(float)
    for n, y in zip(grid, takes, strict=True):
        a, b = [
            10 * np.log10(np.mean(y[i : i + 35 * 48] ** 2)) for i in (0, 3 * (8640 + n))
        ]
        writer.writerow([k, n, *np.round([a, b, b - a], 5)])
