"""One fresh profile per strike. Only numeric features are retained."""

import csv
import json
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

root = Path(__file__).resolve().parent
sys.path.insert(0, str(root.parent / "material"))
from observation import LAYERS, analyse, grid, reliable

sys.path.insert(0, str(root.parent / "soft"))
from listen import bands, times


def read(path):
    return {
        (int(r["key"]), int(r["v"])): r
        for r in csv.DictReader((root.parent / path).open())
    }


def reference(lib):
    starts = reliable()
    ref = read("soft/ref.csv")
    for v in [38, 115, 76]:
        r = ref[86, v]
        yield [86, v, *[r["f" + str(t)] for t in times[1:] if t >= 1000]]
        path = Path(lib) / f"Piano.{LAYERS[v]}.E1.aiff"
        raw = subprocess.check_output(
            [
                "ffmpeg",
                "-v",
                "error",
                "-i",
                path,
                "-t",
                "5",
                "-ac",
                "2",
                "-ar",
                "44100",
                "-f",
                "f32le",
                "-",
            ]
        )
        x = np.frombuffer(raw, "<f4").reshape(-1, 2)[:, 0]
        yield [28, v, *analyse(28, x, 44100, float(starts[28, v]["start"]))[:-1]]


def pickup(jobs):
    raw = subprocess.check_output(
        ["node", root / "render.cjs", grid.wasm], input=json.dumps(jobs).encode()
    )
    return grid.pickup(np.frombuffer(raw, "<f4").reshape(len(jobs), 115200, 3))


def measure(jobs):
    out = []
    for (i, [k], v, _), y in zip(jobs, pickup(jobs), strict=True):
        x = y[:, int(k >= 60)].astype(float)
        a = grid.inspect(x, 48000, k)
        curve = (
            bands(k, x, 48000, a[9])[8:19]
            if k == 86
            else analyse(k, x, 48000, a[9])[:-1]
        )
        out.append([i, k, v, *a[:5], *curve])
    return out


def setup(source, folder):
    src = Path(source).resolve()
    grid.mic = Path(folder) / "room.cjs"
    grid.mic.write_text(
        src.read_text()
        .replace("const n = 57600;", "const n = 115200;")
        .replace("__dirname", json.dumps(str(src.parent)))
    )


if __name__ == "__main__":
    grid.wasm, mic, lib = sys.argv[1:]
    with tempfile.TemporaryDirectory() as temp, ThreadPoolExecutor(3) as pool:
        setup(mic, temp)
        jobs = [
            [[i, [k], v, None] for v in (38, 115, 76)]
            for k, ids in [(86, range(1401, 1407)), (28, [1401, 1407, 1408, 1409])]
            for i in ids
        ]
        w = csv.writer(sys.stdout, lineterminator="\n")
        w.writerow(
            ["id", "key", "v", "upper", "attack", "body", "late", "tail"]
            + ["window" + str(i) for i in range(1, 12)]
        )
        for k, v, *data in reference(lib):
            w.writerow(["ref", k, v, *[""] * 5, *data, *[""] * (11 - len(data))])
        for rows in pool.map(measure, jobs):
            for row in rows:
                w.writerow([*row, *[""] * (19 - len(row))])
            sys.stdout.flush()
