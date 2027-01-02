"""Count how often a wind instrument of shared/keisan-wind ends on the wrong note. Python standard library only.

usage: measure.py OLD NEW [CACHE]       write notes.csv, instruments.csv and slurs.csv next to this file
       measure.py steps STEPS [CACHE]   write steps.csv
       measure.py pitch OLD NEW         write strength.csv and drift.csv: the pitch of the organ
       measure.py pieces OLD NEW OUT    write the two sounds of the spectrograms

OLD, NEW and STEPS are built programs "keisan-wind". The README says how to build them.
CACHE is a folder that keeps the output of every run, so that an interrupted measurement can go on.
"""
import array
import cmath
import csv
import io
import math
import os
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
CHANGED = ("pipe-organ", "clarinet", "soprano-saxophone", "contrabassoon", "bass-flute")  # The other 36 sound exactly as before.
# Each step keeps the changes of the steps above it. All use the old blowing.
STEPS = {"before": {}, "same wind at every strength": {"EVEN": "0.5"}, "no slow drift": {"DRIFT": "0"}, "valve opens in 20 ms": {"START": "20"},
         "counted from 0.4 s": {"FROM": "0.4"}}
RATE = 48_000
KINDS = ("higher_note", "lower_note", "off_pitch", "unsteady")
PASSAGE = [(48, 30), (52, 110), (55, 30), (60, 110), (64, 30), (67, 110), (72, 30), (76, 110)]  # key and strength of 127


def run(program, *words, **more):
    return subprocess.run([program, *map(str, words)], check=True, capture_output=True, text=True, **more).stdout


def hear(program, name, start, cache, label, **more):
    """Play every key with 12 noises, from number start on, at four strengths. Returns {key: row}."""
    path = cache / f"{label}-{name}-{start}.csv" if cache else None
    if path and path.exists():
        text = path.read_text()
    else:
        text = run(program, name, "hear", 12, 0, 127, start, **more)
        if path:
            path.write_text(text)
    return {int(r["key"]): {k: int(v) for k, v in r.items() if k != "instrument"} for r in csv.DictReader(io.StringIO(text))}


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


def compare(old, new, cache):
    names = [line.split()[0] for line in run(new, "list").splitlines()]
    with ThreadPoolExecutor(4) as pool:
        for name, same in zip(names, pool.map(lambda n: identical(old, new, n), names)):
            assert same == (name not in CHANGED), name
        job = lambda program, label, name, start: pool.submit(hear, program, name, start, cache, label)
        jobs = {n: [job(p, label, n, start) for start in (0, 24) for label, p in (("old", old), ("new", new)) if n in CHANGED or (start == 0 and label == "new")]
                for n in names}
        found = {n: [f.result() for f in part] for n, part in jobs.items()}
        count = lambda part: [int(w) for w in run(part[0], part[1], "slurs").split() if w.isdigit()]
        joined = list(pool.map(count, [(p, n) for n in CHANGED if n != "pipe-organ" for p in (old, new)]))
    notes, table = [], []
    for name in names:
        # Noises 1 to 24 helped to choose the blowing. Noises 25 to 36 did not.
        before, after, old_fresh, new_fresh = found[name] if name in CHANGED else (found[name] * 2 + [{}, {}])
        row = dict(instrument=name, changed="yes" if name in CHANGED else "no", notes=sum(r["notes"] for r in after.values()))
        for when, part, fresh in (("before", before, old_fresh), ("after", after, new_fresh)):
            row[f"wrong_{when}"] = sum(map(wrong, part.values()))
            row[f"fresh_wrong_{when}"] = sum(map(wrong, fresh.values())) if fresh else ""
            row[f"keys_mostly_wrong_{when}"] = " ".join(str(k) for k, r in part.items() if 2 * r["right"] < r["notes"])
            for kind in KINDS:
                row[f"{kind}_{when}"] = sum(r[kind] for r in part.values())
        table.append(row)
        if name in CHANGED:
            notes += [dict(instrument=name, key=key, notes=before[key]["notes"], wrong_before=wrong(before[key]), wrong_after=wrong(after[key]),
                           fresh_wrong_before=wrong(old_fresh[key]), fresh_wrong_after=wrong(new_fresh[key])) for key in before]
    write("instruments.csv", table)
    write("notes.csv", notes)
    write("slurs.csv", [dict(instrument=n, slurs=joined[2 * i][0], wrong_before=joined[2 * i][1], wrong_after=joined[2 * i + 1][1])
                        for i, n in enumerate(n for n in CHANGED if n != "pipe-organ")])


def steps(program, cache):
    rows, more = [], {}
    for i, (label, change) in enumerate(STEPS.items()):
        more = {**more, **change}
        part = hear(program, "pipe-organ", 24, cache, f"step{i}", env={**os.environ, **more})
        row = dict(step=label)
        for title, low, high in (("keys_36_47", 36, 47), ("keys_48_63", 48, 63), ("keys_64_96", 64, 96), ("keys_97_120", 97, 120)):
            inside = [r for k, r in part.items() if low <= k <= high]
            row[title] = f"{sum(map(wrong, inside))}/{sum(r['notes'] for r in inside)}"
        rows.append(row)
    write("steps.csv", rows)


def pitch(program, key, strength, seconds):
    """Play one organ note. Returns (time, cents away from the key) every 50 ms, from the phase of its fundamental."""
    with tempfile.TemporaryDirectory() as folder:
        score, sound = Path(folder) / "one.txt", Path(folder) / "one.wav"
        score.write_text(f"0.00 on {key} {strength}\n{seconds:.2f} off {key}\n{seconds + .1:.2f} end\n")
        run(program, "pipe-organ", score, sound)
        data = sound.read_bytes()
    x = array.array("f", data[data.index(b"data") + 8:])[::2]  # left channel, 48 kHz
    hz, size, hop = 440 * 2 ** ((key - 69) / 12), 9600, 2400
    window = [.5 - .5 * math.cos(2 * math.pi * i / size) for i in range(size)]
    turn = [w * cmath.exp(-2j * math.pi * hz * i / RATE) for i, w in enumerate(window)]
    phase = lambda at: cmath.phase(sum(a * b for a, b in zip(x[at:at + size], turn)) * cmath.exp(-2j * math.pi * hz * at / RATE))
    angles = [phase(at) for at in range(0, int(seconds * RATE) - size, hop)]
    steps = [(b - a + math.pi) % (2 * math.pi) - math.pi for a, b in zip(angles, angles[1:])]
    return [((i + .5) * hop / RATE + size / 2 / RATE, 1200 * math.log2(1 + s * RATE / hop / 2 / math.pi / hz)) for i, s in enumerate(steps)]


def pitches(old, new):
    with ThreadPoolExecutor(4) as pool:
        both = lambda keys: [(w, p, k, v) for w, p in (("before", old), ("after", new)) for k, v in keys]
        jobs = both([(k, v) for k in (48, 60, 72, 84) for v in range(15, 128, 16)])
        rows = []
        for (when, _, key, strength), line in zip(jobs, pool.map(lambda j: pitch(j[1], j[2], j[3], 2.0), jobs)):
            late = [c for at, c in line if at > 1]
            rows.append(dict(program=when, key=key, strength=strength, cents=f"{sum(late) / len(late):.2f}"))
        write("strength.csv", rows)
        jobs = both([(72, 76)])
        write("drift.csv", [dict(program=j[0], key=j[2], time_s=f"{at:.3f}", cents=f"{c:.3f}")
                            for j, line in zip(jobs, pool.map(lambda j: pitch(j[1], j[2], j[3], 4.0), jobs)) for at, c in line if at > .4])


def pieces(old, new, out):
    for label, program in (("old", old), ("new", new)):
        (out / label).mkdir(parents=True, exist_ok=True)
        score = out / "organ.txt"
        score.write_text("".join(f"{.5 * i:.2f} on {k} {v}\n{.5 * i + .42:.2f} off {k}\n" for i, (k, v) in enumerate(PASSAGE)) + f"{.5 * len(PASSAGE) + .5:.2f} end\n")
        run(program, "pipe-organ", score, out / label / "organ.wav")


if __name__ == "__main__":
    words = sys.argv[1:]
    cached = lambda i: Path(words[i]) if len(words) > i else None
    if words[0] == "steps":
        steps(words[1], cached(2))
    elif words[0] == "pitch":
        pitches(words[1], words[2])
    elif words[0] == "pieces":
        pieces(words[1], words[2], Path(words[3]))
    else:
        compare(words[0], words[1], cached(2))
