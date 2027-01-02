"""Measure how notes start when the tongue lets the breath go, in shared/keisan-wind. Python standard library only.

usage: measure.py OLD NEW [CACHE]   write touches.csv, notes.csv, relearned.csv, repeats.csv and wave.csv next to this file
       measure.py floor TRIAL          write floor.csv. TRIAL is built with floor.patch
       measure.py pieces NEW OUT    write the two sounds of the spectrograms

OLD and NEW are built programs "keisan-wind". The README says how to build them.
CACHE is a folder that keeps the output of every run, so that an interrupted measurement can go on.
"""
import array
import csv
import io
import math
import os
import statistics
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
RATE = 48_000
TOUCHES = ("breath", "soft", "hard")
NO_TONGUE = ("pipe-organ", "accordion", "bandoneon", "harmonica", "melodica", "reed-organ", "sho")
RELEARNED = ("bass-clarinet", "contrabass-clarinet", "bassoon", "contrabassoon", "bass-flute")
LOW = ("contrabassoon", "bassoon", "contrabass-clarinet", "bass-clarinet", "baritone-saxophone", "tuba", "bass-trombone")
SHOWN = ("alto-saxophone", 60)  # the waveform of repeated notes
MELODY = (60, 60, 62, 64, 64, 62, 60, 60)


def run(program, *words, **more):
    return subprocess.run([program, *map(str, words)], check=True, capture_output=True, text=True, **more).stdout


def hear(program, name, start, touch, cache, label):
    """Play every key with 12 noises, from number start on, at four strengths. Returns {key: row}."""
    path = cache / f"{label}-{name}-{start}-{touch}.csv" if cache else None
    if path and path.exists():
        text = path.read_text()
    else:
        text = run(program, name, "hear", 12, 0, 127, start, *([touch] if label == "new" else []))
        if path:
            path.write_text(text)
    return {int(r["key"]): r for r in csv.DictReader(io.StringIO(text))}


def write(name, rows):
    with (HERE / name).open("w", newline="") as file:
        out = csv.DictWriter(file, list(rows[0]), lineterminator="\n")
        out.writeheader()
        out.writerows(rows)


def wrong(row):
    return row["notes"] - row["right"]


def identical(old, new, name):
    """Compare every sample of a short note on each key."""
    with tempfile.TemporaryDirectory() as folder:
        paths = [Path(folder) / part for part in ("old", "new")]
        for program, path in zip((old, new), paths):
            run(program, name, "scan", path)
        return paths[0].read_bytes() == paths[1].read_bytes()


def total(part, *columns):
    return sum(int(r[c]) for r in part.values() for c in columns)


def sound(program, name, score, room=0):
    """Play a score of (time, words). Returns the left channel."""
    with tempfile.TemporaryDirectory() as folder:
        notes, out = Path(folder) / "one.txt", Path(folder) / "one.wav"
        notes.write_text("".join(f"{t:.3f} {w}\n" for t, w in score))
        run(program, name, notes, out, "--room", room)
        data = out.read_bytes()
    return array.array("f", data[data.index(b"data") + 8:])[::2]


def loudness(x, width):
    """Mean square over width samples, every 1 ms."""
    sums = [0.0]
    for v in x:
        sums.append(sums[-1] + v * v)
    return [(sums[i + width] - sums[i]) / width for i in range(0, len(x) - width, RATE // 1000)]


def repeat(program, name, key, touch):
    """The same key twice, the second time 0.6 s after the first and without a gap. Returns the dip in dB and the times around it in ms."""
    x = sound(program, name, [(0, f"tongue {touch}"), (0, f"on {key} 90"), (.6, f"off {key}"), (.6, f"on {key} 90"), (1.2, f"off {key}"), (1.3, "end")])
    width = max(round(RATE / (440 * 2 ** ((key - 69) / 12))), 48)
    level = loudness(x, width)
    half = .25 * statistics.median(level[400:580])
    low = min(range(595, 700), key=lambda i: level[i])
    back = next((i for i in range(low, len(level)) if level[i] >= half), None)
    return 10 * math.log10(max(level[low], 1e-12) / half * .25), low - 600, None if back is None else back - 600


def compare(old, new, cache):
    every = [line.split()[0] for line in run(new, "list").splitlines()]
    names = [n for n in every if n not in NO_TONGUE]
    with ThreadPoolExecutor(4) as pool:
        # without the tongue, every other instrument still gives the same samples
        for name, same in zip(every, pool.map(lambda n: identical(old, new, n), every)):
            assert same == (name not in RELEARNED), name
        slurs = list(pool.map(lambda j: [int(w) for w in run(*j, "slurs").split() if w.isdigit()], [(p, n) for n in RELEARNED for p in (old, new)]))
        jobs = {(n, t, s): pool.submit(hear, new, n, s, t, cache, "new") for n in names for t in TOUCHES for s in (0, 24)}
        before = {(n, s): pool.submit(hear, old, n, s, "breath", cache, "old") for n in RELEARNED for s in (0, 24)}
        found = {k: f.result() for k, f in jobs.items()}
        before = {k: f.result() for k, f in before.items()}
        middle = {n: sorted(found[n, "breath", 0])[len(found[n, "breath", 0]) // 2] for n in names}
        rows = list(pool.map(lambda j: repeat(new, j[0], middle[j[0]], j[1]), [(n, t) for n in names for t in TOUCHES]))
    table = []
    for n in names:
        row = dict(instrument=n, notes=2 * total(found[n, "breath", 0], "notes"))
        for t in TOUCHES:
            both = [found[n, t, s] for s in (0, 24)]
            row[f"wrong_{t}"] = sum(total(p, "notes") - total(p, "right") for p in both)
            row[f"rise_ms_{t}"] = f"{statistics.median(float(r['rise_ms']) for p in both for r in p.values() if r['rise_ms']):.1f}"
        table.append(row)
    write("touches.csv", table)
    write("notes.csv", [dict(instrument=n, key=k, notes=96, **{f"wrong_{t}": sum(int(found[n, t, s][k]["notes"]) - int(found[n, t, s][k]["right"]) for s in (0, 24)) for t in TOUCHES})
                        for n in names for k in found[n, "breath", 0]])
    write("relearned.csv", [dict(instrument=n, notes=2 * total(before[n, 0], "notes"),
                                 wrong_before=sum(total(before[n, s], "notes") - total(before[n, s], "right") for s in (0, 24)),
                                 wrong_after=sum(total(found[n, "breath", s], "notes") - total(found[n, "breath", s], "right") for s in (0, 24)),
                                 slurs=slurs[2 * i][0], slurs_wrong_before=slurs[2 * i][1], slurs_wrong_after=slurs[2 * i + 1][1]) for i, n in enumerate(RELEARNED)])
    write("repeats.csv", [dict(instrument=n, key=middle[n], touch=t, dip_db=f"{rows[3 * i + j][0]:.1f}", lowest_ms=rows[3 * i + j][1], back_ms=rows[3 * i + j][2])
                          for i, n in enumerate(names) for j, t in enumerate(TOUCHES)])
    wave = []
    for t in TOUCHES:
        name, key = SHOWN
        x = sound(new, name, [(0, f"tongue {t}"), (0, f"on {key} 90"), (.5, f"off {key}"), (.5, f"on {key} 90"), (1, f"off {key}"), (1.1, "end")])
        top = max(map(abs, x))
        for i in range(round(.42 * RATE), round(.66 * RATE), 24):
            part = x[i:i + 24]
            wave.append(dict(touch=t, time_s=f"{i / RATE:.4f}", low=f"{min(part) / top:.4f}", high=f"{max(part) / top:.4f}"))
    write("wave.csv", wave)


def floor(program):
    """Notes up to key 56, when the breath never returns faster than in so many periods of the note."""
    def one(job):
        name, touch, periods = job
        text = run(program, name, "hear", 12, 0, 56, 24, touch, env={**os.environ, "PERIODS": str(periods)})
        rows = list(csv.DictReader(io.StringIO(text)))
        count = lambda column: sum(int(r[column]) for r in rows)
        return dict(instrument=name, touch=touch, periods=periods, notes=count("notes"), wrong=count("notes") - count("right"),
                    rise_ms=f"{statistics.median(float(r['rise_ms']) for r in rows if r['rise_ms']):.1f}")
    with ThreadPoolExecutor(4) as pool:
        write("floor.csv", list(pool.map(one, [(n, t, k) for n in LOW for t in TOUCHES[1:] for k in (0, .5, 1, 1.5)])))


def pieces(program, out):
    for touch in ("breath", "hard"):
        (out / touch).mkdir(parents=True, exist_ok=True)
        score = out / f"{touch}.txt"
        lines = [f"0.00 tongue {touch}"]
        for i, k in enumerate(MELODY):
            lines += [f"{.4 * i:.2f} on {k} 90", f"{.4 * i + .36:.2f} off {k}"]
        score.write_text("\n".join([*lines, f"{.4 * len(MELODY) + .5:.2f} end"]) + "\n")
        run(program, "alto-saxophone", score, out / touch / "alto-saxophone.wav")


if __name__ == "__main__":
    words = sys.argv[1:]
    if words[0] == "floor":
        floor(words[1])
    elif words[0] == "pieces":
        pieces(words[1], Path(words[2]))
    else:
        compare(words[0], words[1], Path(words[2]) if len(words) > 2 else None)
