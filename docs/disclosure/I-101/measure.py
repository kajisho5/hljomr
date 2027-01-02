"""Compare the clarinets and saxophones before and after the new choice of blowing. Needs NumPy.

usage: measure.py OLD NEW CACHE     write keys.csv, instruments.csv and wave.csv next to this file
       measure.py pieces OLD NEW OUT   write the two sounds of the spectrograms

OLD and NEW are built programs "keisan-wind". The README says how to build them.
CACHE is a folder that keeps the output of every run, so that an interrupted measurement can go on.
"""
import csv
import io
import statistics
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

from choose import TOUCHES, VALUES, choose, read

HERE = Path(__file__).resolve().parent
RATE = 48_000
FIRST, NOISES = 300, 24  # noises that took no part in any choice
SHOWN = ("alto-saxophone", 61)  # the waveform
MELODY = (60, 62, 64, 65, 67, 65, 64, 62)


def run(program, *words):
    return subprocess.run([program, *map(str, words)], check=True, capture_output=True, text=True).stdout


def hear(program, name, touch, path):
    """Each key with four strengths and 24 noises: notes, wrong notes and the median time to half the level."""
    if not path.exists():
        path.write_text(run(program, name, "hear", NOISES, 0, 127, FIRST, touch))
    return {int(r["key"]): (int(r["notes"]), int(r["notes"]) - int(r["right"]), r["rise_ms"]) for r in csv.DictReader(io.StringIO(path.read_text()))}


def sound(program, name, score, room=0):
    """Play a score of (time, words). Returns the left channel."""
    with tempfile.TemporaryDirectory() as folder:
        notes, out = Path(folder) / "one.txt", Path(folder) / "one.wav"
        notes.write_text("".join(f"{t:.3f} {w}\n" for t, w in score))
        run(program, name, notes, out, "--room", room)
        data = out.read_bytes()
    return np.frombuffer(data[data.index(b"data") + 8:], dtype="<f4")[::2].astype(float)


def write(name, rows):
    with (HERE / name).open("w", newline="") as file:
        out = csv.DictWriter(file, list(rows[0]), lineterminator="\n")
        out.writeheader()
        out.writerows(rows)


def compare(old, new, cache):
    table = read()
    builds = {"before": old, "after": new}
    with ThreadPoolExecutor(4) as pool:
        bad = {(n, b, t): pool.submit(hear, p, n, t, cache / f"{b}-{n}-{t}.csv") for n in table for b, p in builds.items() for t in TOUCHES}
        slurs = {(n, b): pool.submit(run, p, n, "slurs") for n in table for b, p in builds.items()}
        bad = {k: f.result() for k, f in bad.items()}
        slurs = {k: [int(w) for w in f.result().split() if w.isdigit()] for k, f in slurs.items()}
    rows, whole = [], []
    for n, keys in table.items():
        way = {k: c if any(keys[k][c][v] != keys[k]["old"][v] for v in VALUES) else "old" for k, c in choose(keys).items()}
        own = []
        for k in sorted(keys):
            row = dict(instrument=n, key=k, choice=way[k], notes=bad[n, "before", "breath"][k][0])
            for t in TOUCHES:
                row.update({f"wrong_{t}_{b}": bad[n, b, t][k][1] for b in builds})
            row.update({f"rise_ms_{t}_{b}": bad[n, b, t][k][2] for t in TOUCHES for b in builds})
            row.update(off_db_before=keys[k]["old"]["off_db"], off_db_after=keys[k][way[k]]["off_db"])
            own.append(row)
        rows += own
        line = dict(instrument=n, keys=len(own), changed=sum(r["choice"] != "old" for r in own), notes=sum(r["notes"] for r in own))
        line.update({c: sum(r[c] for r in own) for t in TOUCHES for c in (f"wrong_{t}_before", f"wrong_{t}_after")})
        for c in (*(f"rise_ms_{t}" for t in TOUCHES), "off_db"):
            both = [r for r in own if r[f"{c}_before"] and r[f"{c}_after"]]  # a key without a right note has no time
            line.update({f"{c}_{b}": f"{statistics.median(float(r[f'{c}_{b}']) for r in both):.1f}" for b in builds})
        line.update(slurs=slurs[n, "before"][0], slurs_wrong_before=slurs[n, "before"][1], slurs_wrong_after=slurs[n, "after"][1])
        whole.append(line)
    write("keys.csv", rows)
    write("instruments.csv", whole)
    wave, (name, key) = [], SHOWN
    for b, p in builds.items():
        x = sound(p, name, [(0, "tongue hard"), (.02, f"on {key} 89"), (.5, f"off {key}"), (.6, "end")])
        x = x / abs(x[:RATE // 2]).max()
        for i in range(0, RATE // 5, 24):
            wave.append(dict(build=b, time_ms=f"{i / RATE * 1000 - 20:.1f}", low=f"{x[i:i + 24].min():.4f}", high=f"{x[i:i + 24].max():.4f}"))
    write("wave.csv", wave)


def pieces(old, new, out):
    for b, p in (("before", old), ("after", new)):
        (out / b).mkdir(parents=True, exist_ok=True)
        lines = ["0.00 tongue hard"]
        for i, k in enumerate(MELODY):
            lines += [f"{.3 * i:.2f} on {k} 89", f"{.3 * i + .27:.2f} off {k}"]
        score = out / f"{b}.txt"
        score.write_text("\n".join([*lines, f"{.3 * len(MELODY) + .5:.2f} end"]) + "\n")
        run(p, "alto-saxophone", score, out / b / "alto-saxophone.wav")


if __name__ == "__main__":
    words = sys.argv[1:]
    if words[0] == "pieces":
        pieces(words[1], words[2], Path(words[3]))
    else:
        compare(words[0], words[1], Path(words[2]))
