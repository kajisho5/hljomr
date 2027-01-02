"""Measure how evenly the keys of each instrument sound, before and after this study. Needs NumPy and SciPy.

usage: level.py OLD NEW OUT.csv

OLD and NEW are built programs "render" of shared/keisan. Every key is played alone for 0.6 s at strength 89,
every 3 s, with the usual room. The level is the mean square of these 0.6 s with the weighting of
ITU-R BS.1770, both channels added.
"""
import csv
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from scipy.signal import lfilter

RATE = 48_000
SHELF = [1.53512485958697, -2.69169618940638, 1.19839281085285], [1, -1.69065929318241, .73248077421585]
HIGH = [1, -2, 1], [1, -1.99004745483398, .99007225036621]


def levels(program, name, low, high):
    with tempfile.TemporaryDirectory(dir="/dev/shm") as folder:
        score, out = Path(folder) / "one.txt", Path(folder) / "one.wav"
        lines = []
        for i in range(high - low + 1):
            lines += [f"{.1 + 3 * i:.3f} on {low + i} 89", f"{.7 + 3 * i:.3f} off {low + i}"]
        score.write_text("\n".join([*lines, f"{.1 + 3 * (high - low + 1):.3f} end"]) + "\n")
        subprocess.run([program, name, score, out], check=True, capture_output=True)
        data = out.read_bytes()
    x = np.frombuffer(data[data.index(b"data") + 8:], "<f4").reshape(-1, 2).astype(float)
    x = lfilter(*HIGH, lfilter(*SHELF, x, axis=0), axis=0)
    starts = [int((.1 + 3 * i) * RATE) for i in range(high - low + 1)]
    return [10 * np.log10((x[s:s + int(.6 * RATE)] ** 2).sum(1).mean() + 1e-12) for s in starts]


def main(old, new, out):
    table = [line.split("\t") for line in subprocess.run([new, "list"], check=True, capture_output=True, text=True).stdout.splitlines()]
    table = [(folder, int(low), int(high)) for folder, _, _, low, high in table if int(high) - int(low) > 1]
    with ThreadPoolExecutor(3) as pool:
        both = list(pool.map(lambda t: (levels(old, *t), levels(new, *t)), table))
    with open(out, "w", newline="") as file:
        rows = csv.writer(file, lineterminator="\n")
        rows.writerow(["instrument", "key", "level_db_before", "level_db_after"])
        for (name, low, _), (a, b) in zip(table, both):
            rows.writerows([name, low + i, f"{x:.2f}", f"{y:.2f}"] for i, (x, y) in enumerate(zip(a, b)))


if __name__ == "__main__":
    main(*sys.argv[1:])
