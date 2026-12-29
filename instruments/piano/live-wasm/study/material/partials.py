"""Fit candidates only in windows 10 dB or more above the estimated noise."""

import csv
import json
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from search import grid, root


def read(name):
    return {
        (int(r["key"]), int(r["v"])): r
        for r in csv.DictReader((root.parent / name).open())
    }


def run(batch):
    jobs = [[1300, None, [k], v, [a]] for k, v, a in batch]
    raw = subprocess.check_output(
        ["node", root / "render.cjs", grid.wasm], input=json.dumps(jobs).encode()
    )
    out = []
    for (k, v, a), y in zip(
        batch, grid.pickup(np.frombuffer(raw, "<f4").reshape(-1, 57600, 3))
    ):
        from listen import bands

        x = y[:, 1].astype(float)
        onset = grid.inspect(x, 48000, k)[9]
        metrics = bands(k, np.pad(x, (0, len(x))), 48000, onset)
        out.append([k, v, a, *metrics[19:24]])
    return out


if __name__ == "__main__":
    grid.wasm, grid.mic = sys.argv[1:]
    sys.path.insert(0, str(root.parent / "soft"))
    ref = read("soft/ref.csv")
    cur = read("phase/treble.csv")
    floor = read("soft/floor.csv")
    rows = []
    for k, v in ref:
        e = float(cur[k, v]["u20"]) - float(ref[k, v]["u20"])
        if k == 86 or abs(e) < 1.7 or float(floor[k, v]["u20"] or 0) < 10:
            continue
        rows.extend([[k, v, a] for a in ([0.63, 1.65])])
    w = csv.writer(sys.stdout, lineterminator="\n")
    w.writerow(["key", "v", "gain", "u20", "u100", "u200", "u320", "u440"])
    with ThreadPoolExecutor(2) as pool:
        for part in pool.map(run, [rows[i : i + 8] for i in range(0, len(rows), 8)]):
            w.writerows(part)
            sys.stdout.flush()
