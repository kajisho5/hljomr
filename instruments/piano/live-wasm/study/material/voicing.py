"""Retest loss and felt choices over 2.36 seconds, before committing to a model."""

import csv
import json
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from search import grid, root

sys.path.insert(0, str(root.parent / "soft"))
from listen import bands, times


def run(rows):
    jobs = [[1300, None, [k], v, trial] for k, v, *trial in rows]
    raw = subprocess.check_output(
        ["node", root / "render.cjs", grid.wasm, "--long"],
        input=json.dumps(jobs).encode(),
    )
    out = []
    for row, y in zip(
        rows, grid.pickup(np.frombuffer(raw, "<f4").reshape(-1, 115200, 3))
    ):
        k = row[0]
        x = y[:, 1].astype(float)
        a = grid.inspect(x, 48000, k)
        out.append([*row, *a[:6], *bands(k, x, 48000, a[9])])
    return out


def jobs():
    for k in [85, 86, 91, 92, 93, 94, 95, 96, 97]:
        for pair, third in [(0.56, 0.9), (0.72, 0.65), (0.86, 0.7), (0.62, 0.46)]:
            yield [k, 38, pair, third, 1.0, 1.0, 1.0]
    for k in [79, 80, 81, 85, 86, 87, 89, 91, 92, 93, 94, 96, 99, 104]:
        for v in [38, 76, 115]:
            if (k, v) not in keys:
                continue
            a = keys[k, v]
            e = float(a["1300_upper"]) - float(a["recorded_upper"])
            if abs(e) < 1.7:
                continue
            gain = 1.45 if e < 0 else 0.68
            pair = 0.72 if k in (79, 85, 86) and v == 38 else 1.0
            yield [k, v, pair, 1.0, gain, 1.0, 1.0]
            yield [k, v, pair, 1.0, 1.0, gain, 1.0]


if __name__ == "__main__":
    grid.wasm, path, mode = sys.argv[1:]
    keys = {
        (int(r["key"]), int(r["v"])): r
        for r in csv.DictReader((root.parent / "phase/keys.csv").open())
        if r["use"] == "measured"
    }
    src = Path(path).resolve()
    with tempfile.TemporaryDirectory() as folder, ThreadPoolExecutor(3) as pool:
        grid.mic = Path(folder) / "room.cjs"
        grid.mic.write_text(
            src.read_text()
            .replace("const n = 57600;", "const n = 115200;")
            .replace("__dirname", json.dumps(str(src.parent)))
        )
        w = csv.writer(sys.stdout, lineterminator="\n")
        cols = (
            "pair third excitation2 excitation3plus radiation2"
            if mode == "voicing"
            else "width1 loss1 width2 loss2 kind ratio"
        )
        w.writerow(
            ("key v " + cols + " upper attack body late tail rms").split()
            + ["f" + str(t) for t in times[1:]]
            + [s + str(t) for s in ["u", "h"] for t in times[:5]]
        )
        rows = (
            list(jobs())
            if mode == "voicing"
            else [
                [86, v, x, d, 1.95, 1.0, kind, z]
                for x in [1.62, 1.8, 1.98]
                for d in [0.9, 1.1]
                for kind, z in [(5, 1.0), (5, 1.08), (7, 1.07)]
                for v in [38, 76, 115]
            ]
        )
        for part in pool.map(run, [rows[i : i + 6] for i in range(0, len(rows), 6)]):
            w.writerows(part)
            sys.stdout.flush()
