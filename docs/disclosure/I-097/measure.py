"""Count how often a wind instrument of shared/keisan-wind ends on the wrong note. Python standard library only.

usage: measure.py OLD NEW [CACHE]      write notes.csv, instruments.csv and resonances.csv next to this file
       measure.py ramp SWEEP [CACHE]   write ramp.csv
       measure.py mixed MIXED [CACHE]  write mixed.csv: the new program with the old blowing
       measure.py slurs OLD NEW        write slurs.csv: slurs by 1, 2, 7 and 12 semitones, up and down, that end on a wrong note
       measure.py pieces OLD NEW OUT   render the two passages for the spectrograms

OLD, NEW, SWEEP and MIXED are built programs "keisan-wind". The README says how to build them.
CACHE is a folder that keeps the output of every run, so that an interrupted measurement can go on.
"""
import csv
import io
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
# Reed instruments and three flutes with new ways of blowing. The other 24 sound exactly as before.
CHANGED = ("clarinet eb-clarinet bass-clarinet contrabass-clarinet soprano-saxophone alto-saxophone tenor-saxophone "
           "baritone-saxophone oboe oboe-damore english-horn bassoon contrabassoon bass-flute recorder shakuhachi shinobue").split()
RAMPS = {"0": "-1", "3": "3", "6": "6", "12": "12", "24": "24", "48": "48", "no noise": "-0.0"}
SWEPT = ("clarinet", "alto-saxophone", "oboe", "bassoon")
KINDS = ("higher_note", "lower_note", "off_pitch", "unsteady")
# One note is 0.5 s long. Every key of these passages failed often before.
PASSAGES = {"bassoon": (70, 71, 72, 73, 74, 73, 72, 71), "alto-saxophone": (61, 62, 63, 64, 78, 79, 80, 79)}


def run(program, *words, **more):
    return subprocess.run([program, *map(str, words)], check=True, capture_output=True, text=True, **more).stdout


def hear(program, name, count, cache, label, **more):
    """Play every key with count noises at four strengths. Returns {key: row}."""
    path = cache / f"{label}-{name}-{count}.csv" if cache else None
    if path and path.exists():
        text = path.read_text()
    else:
        text = run(program, name, "hear", count, **more)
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


def compare(old, new, cache):
    names = [line.split()[0] for line in run(new, "list").splitlines()]
    with ThreadPoolExecutor(4) as pool:
        job = lambda program, label, name, count: pool.submit(hear, program, name, count, cache, label)
        twelve = {n: (job(old, "old", n, 12), job(new, "new", n, 12)) for n in names}
        full = {n: (job(old, "old", n, 24), job(new, "new", n, 24)) for n in CHANGED}
        twelve = {n: [f.result() for f in pair] for n, pair in twelve.items()}
        full = {n: [f.result() for f in pair] for n, pair in full.items()}
    notes, table = [], []
    for name in names:
        before, after = twelve[name]
        same = before == after
        assert same == (name not in CHANGED), name
        row = dict(instrument=name, blowing="as before" if same else "changed", notes=sum(r["notes"] for r in after.values()),
                   wrong_before=sum(map(wrong, before.values())), wrong_after=sum(map(wrong, after.values())))
        for kind in KINDS:
            row[f"{kind}_before"], row[f"{kind}_after"] = (sum(r[kind] for r in part.values()) for part in (before, after))
        row["keys_mostly_wrong_before"], row["keys_mostly_wrong_after"] = (
            " ".join(str(k) for k, r in part.items() if 2 * r["right"] < r["notes"]) for part in (before, after))
        # The first 12 noises helped to choose the blowing. Noises 13 to 24 did not.
        if not same:
            fresh = [sum(wrong(full[name][i][k]) - wrong(part[k]) for k in part) for i, part in enumerate((before, after))]
            for key in before:
                notes.append(dict(instrument=name, key=key, notes=before[key]["notes"], wrong_before=wrong(before[key]), wrong_after=wrong(after[key]),
                                  fresh_wrong_before=wrong(full[name][0][key]) - wrong(before[key]),
                                  fresh_wrong_after=wrong(full[name][1][key]) - wrong(after[key])))
        row["fresh_wrong_before"], row["fresh_wrong_after"] = ("", "") if same else fresh
        table.append(row)
    write("instruments.csv", table)
    write("notes.csv", notes)
    write("resonances.csv", [dict(instrument="bassoon", key=73, program=label, frequency_hz=hz, input_impedance=z)
                             for label, program in (("before", old), ("after", new))
                             for hz, z in (line.split(",") for line in run(program, "bassoon", "tube", 73).splitlines()) if float(hz) <= 2000])


def ramp(program, cache):
    with ThreadPoolExecutor(4) as pool:
        jobs = {(n, r): pool.submit(hear, program, n, 12, cache, f"ramp{v}", env={**os.environ, "RAMP": v})
                for r, v in RAMPS.items() for n in SWEPT}
        write("ramp.csv", [dict(instrument=n, periods=r, notes=sum(x["notes"] for x in f.result().values()),
                                wrong=sum(map(wrong, f.result().values()))) for (n, r), f in jobs.items()])


def mixed(program, cache):
    with ThreadPoolExecutor(4) as pool:
        rows = zip(CHANGED, pool.map(lambda n: hear(program, n, 12, cache, "mixed"), CHANGED))
        write("mixed.csv", [dict(instrument=n, notes=sum(r["notes"] for r in part.values()), wrong=sum(map(wrong, part.values()))) for n, part in rows])


def slurs(old, new):
    count = lambda job: [int(w) for w in run(job[0], job[1], "slurs").split() if w.isdigit()]
    with ThreadPoolExecutor(4) as pool:
        found = list(pool.map(count, [(program, n) for n in CHANGED for program in (old, new)]))
        write("slurs.csv", [dict(instrument=n, slurs=found[2 * i][0], wrong_before=found[2 * i][1], wrong_after=found[2 * i + 1][1])
                            for i, n in enumerate(CHANGED)])


def pieces(old, new, out):
    for label, program in (("old", old), ("new", new)):
        (out / label).mkdir(parents=True, exist_ok=True)
        for name, keys in PASSAGES.items():
            score = out / f"{name}.txt"
            score.write_text("".join(f"{.5 * i:.2f} on {k} 76\n{.5 * i + .42:.2f} off {k}\n" for i, k in enumerate(keys)) + f"{.5 * len(keys) + .5:.2f} end\n")
            run(program, name, score, out / label / f"{name}.wav")


if __name__ == "__main__":
    words = sys.argv[1:]
    cached = lambda i: Path(words[i]) if len(words) > i else None
    if words[0] == "ramp":
        ramp(words[1], cached(2))
    elif words[0] == "mixed":
        mixed(words[1], cached(2))
    elif words[0] == "slurs":
        slurs(words[1], words[2])
    elif words[0] == "pieces":
        pieces(words[1], words[2], Path(words[3]))
    else:
        compare(words[0], words[1], cached(2))
