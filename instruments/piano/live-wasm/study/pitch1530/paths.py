"""Compare the same strike before and after the two microphone paths."""

import csv
import json
import subprocess
import sys
from pathlib import Path

import numpy as np
from capture_pitch import pitch

wasm, capsule = sys.argv[1:]
keys = (21, 45, 57, 58, 59, 60, 69, 84)
raw = subprocess.check_output(
    [
        "node",
        Path(__file__).resolve().parents[1] / "decay/strike.cjs",
        wasm,
        "1527",
        "450",
    ],
    input=json.dumps([[k, 76, 1, 1, 1, -1] for k in keys]).encode(),
)
wet = subprocess.check_output(["node", capsule, "duet", "close"], input=raw)
out = csv.writer(sys.stdout, lineterminator="\n")
out.writerow(["k", "path", "early", "late", "shift", "early_h2", "late_h2"])
for k, source, mics in zip(
    keys,
    np.frombuffer(raw, "<f4").reshape(-1, 57600, 3),
    np.frombuffer(wet, "<f4").reshape(-1, 57600, 2),
    strict=True,
):
    f = 440 * 2 ** ((k - 69) / 12)
    for label, x in [
        ("source", source),
        ("L", mics[:, :1]),
        ("R", mics[:, 1:]),
        ("LR", mics),
    ]:
        a, b = (
            pitch(x.astype(float), 48000, f, start, end)
            for start, end in [(30, 475), (495, 1140)]
        )
        out.writerow([k, label, *np.round([a[1], b[1], b[1] - a[1], a[2], b[2]], 4)])
