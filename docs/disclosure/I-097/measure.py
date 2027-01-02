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
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
# Reed instruments and four flutes with new ways of blowing, some also with new tubes.
CHANGED = ("clarinet eb-clarinet bass-clarinet contrabass-clarinet soprano-saxophone alto-saxophone tenor-saxophone "
           "baritone-saxophone oboe oboe-damore english-horn bassoon bass-flute recorder shakuhachi shinobue").split()
NOISE_ONLY = ("contrabassoon", "hichiriki")  # They keep tube and blowing, but the noise comes in slowly. The other 23 sound exactly as before.
RAMPS = {"0": "-1", "3": "3", "6": "6", "12": "12", "24": "24", "48": "48", "no noise": "-0.0"}
SWEPT = ("clarinet", "alto-saxophone", "oboe", "bassoon")
KINDS = ("higher_note", "lower_note", "off_pitch", "unsteady")
# One note is 0.5 s long. Every key of these passages failed often before.
PASSAGES = {"bassoon": (70, 71, 72, 73, 74, 73, 72, 71), "alto-saxophone": (61, 62, 63, 64, 78, 79, 80, 79)}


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
    groups = {n: "new blowing" if n in CHANGED else "noise only" if n in NOISE_ONLY else "as before" for n in names}
    with ThreadPoolExecutor(4) as pool:
        for name, same in zip(names, pool.map(lambda n: identical(old, new, n), names)):
            assert same == (groups[name] == "as before"), name
        job = lambda program, label, name, start: pool.submit(hear, program, name, start, cache, label)
        first = {n: (job(old, "old", n, 0), job(new, "new", n, 0)) for n in names}
        later = {n: (job(old, "old", n, 24), job(new, "new", n, 24)) for n in names if groups[n] != "as before"}
        first = {n: [f.result() for f in pair] for n, pair in first.items()}
        later = {n: [f.result() for f in pair] for n, pair in later.items()}
    notes, table = [], []
    for name in names:
        before, after = first[name]
        row = dict(instrument=name, change=groups[name], notes=sum(r["notes"] for r in after.values()),
                   wrong_before=sum(map(wrong, before.values())), wrong_after=sum(map(wrong, after.values())))
        for kind in KINDS:
            row[f"{kind}_before"], row[f"{kind}_after"] = (sum(r[kind] for r in part.values()) for part in (before, after))
        row["keys_mostly_wrong_before"], row["keys_mostly_wrong_after"] = (
            " ".join(str(k) for k, r in part.items() if 2 * r["right"] < r["notes"]) for part in (before, after))
        # Noises 1 to 24 helped to choose the blowing. Noises 25 to 36 did not.
        row["fresh_wrong_before"], row["fresh_wrong_after"] = (sum(map(wrong, part.values())) for part in later[name]) if name in later else ("", "")
        if name in later:
            notes += [dict(instrument=name, key=key, notes=before[key]["notes"], wrong_before=wrong(before[key]), wrong_after=wrong(after[key]),
                           fresh_wrong_before=wrong(later[name][0][key]), fresh_wrong_after=wrong(later[name][1][key])) for key in before]
        table.append(row)
    write("instruments.csv", table)
    write("notes.csv", notes)
    write("resonances.csv", [dict(instrument="bassoon", key=73, program=label, frequency_hz=hz, input_impedance=z)
                             for label, program in (("before", old), ("after", new))
                             for hz, z in (line.split(",") for line in run(program, "bassoon", "tube", 73).splitlines()) if float(hz) <= 2000])


def ramp(program, cache):
    with ThreadPoolExecutor(4) as pool:
        jobs = {(n, r): pool.submit(hear, program, n, 0, cache, f"ramp{v}", env={**os.environ, "RAMP": v})
                for r, v in RAMPS.items() for n in SWEPT}
        write("ramp.csv", [dict(instrument=n, periods=r, notes=sum(x["notes"] for x in f.result().values()),
                                wrong=sum(map(wrong, f.result().values()))) for (n, r), f in jobs.items()])


def mixed(program, cache):
    with ThreadPoolExecutor(4) as pool:
        rows = zip(CHANGED, pool.map(lambda n: hear(program, n, 0, cache, "mixed"), CHANGED))
        write("mixed.csv", [dict(instrument=n, notes=sum(r["notes"] for r in part.values()), wrong=sum(map(wrong, part.values()))) for n, part in rows])


def slurs(old, new):
    count = lambda job: [int(w) for w in run(job[0], job[1], "slurs").split() if w.isdigit()]
    with ThreadPoolExecutor(4) as pool:
        found = list(pool.map(count, [(program, n) for n in (*CHANGED, *NOISE_ONLY) for program in (old, new)]))
        write("slurs.csv", [dict(instrument=n, slurs=found[2 * i][0], wrong_before=found[2 * i][1], wrong_after=found[2 * i + 1][1])
                            for i, n in enumerate((*CHANGED, *NOISE_ONLY))])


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
