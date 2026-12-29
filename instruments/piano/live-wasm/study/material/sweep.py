"""At fixed pitch, vary one design property on a fresh instance per strike."""

import csv
import json
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from search import grid, root

factors = [
    ("length", 0.03),
    ("gauge", 0.03),
    ("steel_E", 0.06),
    ("linear_density", 0.03),
    ("hammer_mass", 0.08),
    ("felt_K", 0.18),
    ("strike_point", 0.07),
    ("contact_width", 0.2),
    ("bridge_link", 0.1),
    ("board_thickness", 0.05),
    ("board_E", 0.1),
    ("third_return", 0.5),
]


def run(rows):
    raw = subprocess.check_output(
        ["node", root / "render.cjs", grid.wasm],
        input=json.dumps(
            [[1300, None, [k], v, [kind, x]] for i, kind, name, x, k, v in rows]
        ).encode(),
    )
    out = []
    for row, y in zip(
        rows, grid.pickup(np.frombuffer(raw, "<f4").reshape(-1, 57600, 3))
    ):
        k = row[-2]
        x = y[:, int(k >= 60)].astype(float)
        a = grid.inspect(x, 48000, k)
        assert a is not None
        out.append([*row, *a[:6], a[10]])
    return out


if __name__ == "__main__":
    grid.wasm, grid.mic = sys.argv[1:]
    jobs = [
        (1301 + 3 * i + j, i + 1, name, round(x, 4), k, v)
        for i, (name, d) in enumerate(factors)
        for j, x in enumerate([1 - d, 1.0, 1 + d])
        for k in (45, 60, 86)
        for v in (38, 115)
    ]
    w = csv.writer(sys.stdout, lineterminator="\n")
    w.writerow(
        [
            "id",
            "kind",
            "part",
            "ratio",
            "key",
            "v",
            "upper",
            "attack",
            "body",
            "late",
            "tail",
            "rms",
            "peak_hz",
        ]
    )
    with ThreadPoolExecutor(3) as pool:
        for part in pool.map(run, [jobs[i : i + 12] for i in range(0, len(jobs), 12)]):
            w.writerows(part)
            sys.stdout.flush()
