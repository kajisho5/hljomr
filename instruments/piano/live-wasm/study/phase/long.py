"""EXP1261. Recheck longer tails before selecting the playback values."""

import csv
import json
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import grid
import numpy as np

sys.path.insert(0, str(grid.root.parent / "soft"))
from listen import bands, times


def test(row):
    a, b, c, d = row
    trials = [[1200, None, [86], v, row] for v in [38, 76, 115]]
    raw = subprocess.check_output(
        ["node", grid.root / "render.cjs", grid.wasm, "--long"],
        input=json.dumps(trials).encode(),
    )
    data = grid.pickup(np.frombuffer(raw, "<f4").reshape(3, 115200, 3))
    out = []
    for x, (_, _, _, v, _) in zip(data, trials):
        y = x[:, 1].astype(float)
        z = bands(86, y, 48000, grid.inspect(y, 48000, 86)[9])
        out.append([1261, v, a, b, c, d, *z])
    return out


if __name__ == "__main__":
    grid.wasm, path = sys.argv[1:]
    src = Path(path).resolve()
    with tempfile.TemporaryDirectory() as folder, ThreadPoolExecutor(3) as pool:
        grid.mic = Path(folder) / "room.cjs"
        grid.mic.write_text(
            src.read_text()
            .replace("const n = 57600;", "const n = 115200;")
            .replace("__dirname", json.dumps(str(src.parent)))
        )
        w = csv.writer(sys.stdout, lineterminator="\n")
        w.writerow(
            ["id", "v", "width1", "loss1", "width2", "loss2"]
            + ["f" + str(t) for t in times[1:]]
            + [s + str(t) for s in ["u", "h"] for t in times[:5]]
        )
        for rows in pool.map(
            test,
            [
                [a, b, 1.5, 0.35]
                for a in [2.0, 2.15, 2.3, 2.45]
                for b in [0.55, 0.72, 0.9, 1.1]
            ]
            + [[2.3, 0.42, 1.5, 0.15], [1.0, 1.0, 1.0, 1.0]],
        ):
            w.writerows(rows)
            sys.stdout.flush()
