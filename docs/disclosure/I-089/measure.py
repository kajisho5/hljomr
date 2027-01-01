"""Measure the I-086 programs and the changed ones, and write the tables of this study.

usage: measure.py PART OLD [OUT]   (run from the repository root after building the three programs here and in OLD)

OLD is a checkout of commit 8b44df8, which holds the I-086 programs. PART is one of:
  hands    levels with no correction -> the tables in even.rs of the plucked and bowed programs
  voicing  levels of the 88 keys -> VOICING in keys.rs
  levels, piano, boards, leak, felt, bows, search -> a CSV file in OUT
Needs NumPy.
"""
import csv
import random
import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
RATE = 48000
PLUCKED = {"classical-guitar": (40, 83), "acoustic-guitar": (40, 84), "ukulele": (60, 84), "mandolin": (55, 93),
           "bouzouki": (48, 88), "lute": (43, 81), "oud": (36, 79), "banjo": (50, 89), "shamisen": (47, 84),
           "biwa": (40, 79), "sitar": (43, 81), "harp": (24, 103), "harpsichord": (29, 89), "zither": (36, 91)}
BOWED = {"violin": (55, 100), "viola": (48, 93), "cello": (36, 81), "double-bass": (28, 67),
         "viola-da-gamba": (38, 86), "erhu": (62, 93)}
# How I-086 played the bowed instruments
BEFORE = {
    "violin": "press0=.53 press1=.78 beta0=.13 beta1=.1 speed0=.069 speed1=.239 start0=70 start1=24 nip=.35 grit=.22",
    "viola": "press0=.36 press1=.528 beta0=.13 beta1=.1 speed0=.059 speed1=.193 start0=100 start1=38 nip=.35 grit=.22",
    "cello": "press0=.36 press1=.552 beta0=.13 beta1=.095 speed0=.039 speed1=.135 start0=120 start1=45 nip=.35 grit=.22",
    "double-bass": "press0=.384 press1=.576 beta0=.12 beta1=.085 speed0=.039 speed1=.12 start0=150 start1=60 nip=.35 "
                   "grit=.32",
    "viola-da-gamba": "press0=.384 press1=.576 beta0=.14 beta1=.11 speed0=.039 speed1=.12 start0=150 start1=70 nip=.35 "
                      "grit=.26",
    "erhu": "press0=.422 press1=.528 beta0=.12 beta1=.1 speed0=.058 speed1=.18 start0=90 start1=40 nip=.35 grit=.26"}
RINGING = ("harp", "zither")  # Their strings keep ringing after the key is released, so each note starts from silence.
STROKES = (45, 64, 83, 102)
# Time to fall by 20 dB on a small upright piano, in seconds. Wogram, KTH lecture on the decay of the piano tone
WOGRAM = {48: 3.8, 50: 3.4, 60: 1.7, 62: 3.3, 66: 3.5, 67: 0.7, 69: 2.3}


def program(root, name):
    if name == "piano":
        return [root / "instruments/piano/keisan-grand-strike/engine/target/release/render"]
    crate = "keisan-bow" if name in BOWED else "keisan-pluck"
    return [root / f"shared/{crate}/target/release/{crate}", name]


def play(root, name, notes, every, hold, options=()):
    """Play (key, velocity 1-127) one after another. Returns one stereo array per note, starting at its onset."""
    if name in RINGING and len(notes) > 1:
        return [play(root, name, [note], every, hold, options)[0] for note in notes]
    with tempfile.TemporaryDirectory() as folder:
        text, sound = Path(folder) / "notes.txt", Path(folder) / "notes.wav"
        text.write_text("".join(f"{i * every + .1:.3f} on {k} {v}\n{i * every + .1 + hold:.3f} off {k}\n"
                                for i, (k, v) in enumerate(notes)) + f"{len(notes) * every:.3f} end\n")
        said = subprocess.run([*program(root, name), text, sound, "--room", "0", *options], check=True, capture_output=True, text=True)
        data = sound.read_bytes()
    x = np.frombuffer(data[data.index(b"data") + 8:], "<f4").reshape(-1, 2).astype(float)
    if name in RINGING:  # The program scales every file to the same peak. Undo it with the peak that it prints.
        x *= 2 * float(re.search(r"peak ([\d.]+)", said.stdout)[1])
    return [x[int((i * every + .1) * RATE):int((i * every + .1 + hold) * RATE)] for i in range(len(notes))]


def level(x, start=0.0, end=1.0):
    """Mean energy of both channels in dB. Adding the channels first would let them cancel."""
    return 10 * np.log10((x[int(start * RATE):int(end * RATE)] ** 2).sum(1).mean() + 1e-20)


def spread(values, degree=3):
    """Distance from a smooth curve over the keys."""
    x = np.linspace(-1, 1, len(values))
    return np.asarray(values) - np.polyval(np.polyfit(x, values, degree), x)


def together(function, jobs, workers=4):
    with ThreadPoolExecutor(workers) as pool:
        return list(pool.map(function, jobs))


def write(path, rows):
    with open(path, "w", newline="") as file:
        table = csv.DictWriter(file, rows[0].keys(), lineterminator="\n")
        table.writeheader()
        table.writerows(rows)


def key_levels(root, name, velocity, options=()):
    low, high = (BOWED | PLUCKED)[name]
    return [level(x) for x in play(root, name, [(k, velocity) for k in range(low, high + 1)], 1.6, 1.1, options)]


def hands(old, out):
    """70 % of the unevenness with no correction, averaged over four strokes.

    Two strings of one course beat in a new way at every stroke, so one stroke can be 8 dB off."""
    jobs = [(n, v) for n in PLUCKED | BOWED for v in STROKES]
    found = dict(zip(jobs, together(lambda j: spread(key_levels(ROOT, *j, ("--hands", "0"))), jobs)))
    for crate, names in (("pluck", PLUCKED), ("bow", BOWED)):
        rows = ""
        for n, (low, _) in names.items():
            table = np.clip(-7 * np.mean([found[n, v] for v in STROKES], 0), -70, 70).round().astype(int)
            rows += f'    ("{n}", {low}, &[{", ".join(map(str, table))}]),\n'
        path = ROOT / f"shared/keisan-{crate}/src/even.rs"
        text = path.read_text()
        path.write_text(re.sub(r"(const HANDS[^\n]*\n).*?(\];\n)", lambda m: m[1] + rows + m[2], text, flags=re.S))


def piano_levels(root, options=(), velocity=75):
    """Level of each key from 20 ms to 0.52 s after the blow."""
    parts = together(lambda part: play(root, "piano", [(k, velocity) for k in range(21, 109)][part::8], 4, 3.5,
                                       ("--resonance", "0", *options)), range(8))
    return [parts[i % 8][i // 8] for i in range(88)]


def voicing(old, out):
    """Move each key to a smooth curve through the stereo level of the I-086 piano."""
    curve = [level(x, .02, .52) for x in piano_levels(old)]
    curve = np.array(curve) - spread(curve, 5)
    table = curve - [level(x, .02, .52) for x in piano_levels(ROOT, ("--voicing", "0"))]
    path = ROOT / "instruments/piano/keisan-grand-strike/engine/src/keys.rs"
    rows = "".join(f"    {x:.1f},\n" for x in table)
    path.write_text(re.sub(r"(pub const VOICING[^\n]*\n).*?(\];)", lambda m: m[1] + rows + m[2], path.read_text(),
                           flags=re.S))


def levels(old, out):
    jobs = [(w, n, v) for n in PLUCKED | BOWED for v in STROKES for w in ("before", "none", "after")]
    one = lambda j: key_levels(old if j[0] == "before" else ROOT, j[1], j[2], ("--hands", "0") if j[0] == "none" else ())
    found = dict(zip(jobs, together(one, jobs)))
    rows = []
    for n, (low, _) in (PLUCKED | BOWED).items():
        for v in STROKES:
            off = [spread(found[w, n, v]) for w in ("before", "none", "after")]
            rows += [dict(instrument=n, velocity=v, key=low + i, before_db=f"{a:.2f}", uncorrected_db=f"{b:.2f}",
                          after_db=f"{c:.2f}") for i, (a, b, c) in enumerate(zip(*off))]
    write(out / "levels.csv", rows)


def spectrum(x, seconds=.5):
    n = int(seconds * RATE)
    power = (np.abs(np.fft.rfft(x[:n] * np.hanning(n)[:, None], 4 * RATE, axis=0)) ** 2).sum(1)
    return np.arange(len(power)) / 4, power


def features(x):
    hz, power = spectrum(x)
    return dict(level_db=round(level(x, .02, .52), 2), centroid_hz=round((hz * power).sum() / power.sum(), 1),
                first_db_per_s=round(2 * (level(x, .05, .25) - level(x, .55, .75)), 1),
                later_db_per_s=round((level(x, 1, 1.2) - level(x, 3, 3.2)) / 2, 1))


def piano(old, out):
    rows = []
    for which, root in (("before", old), ("after", ROOT)):
        for v in (40, 75, 112):
            rows += [dict(version=which, velocity=v, key=21 + i, **features(x))
                     for i, x in enumerate(piano_levels(root, velocity=v))]
    write(out / "piano_keys.csv", rows)


def boards(old, out):
    """Scatter around the median of seven neighbours for 24 sets of random soundboard modes."""
    rows = []
    for board in range(24):
        got = [features(x) for x in piano_levels(ROOT, ("--board", str(board), "--leak", "1", "--hard", "1",
                                                        "--voicing", "0"))]
        row = dict(board=board)
        for name, unit in (("level_db", "db"), ("centroid_hz", "semitones"), ("first_db_per_s", "db_per_s")):
            y = np.array([g[name] for g in got])
            y = 12 * np.log2(y) if unit == "semitones" else y
            off = np.array([y[i] - np.median(y[max(0, i - 3):i + 4]) for i in range(80)])
            row |= {f"{name.split('_')[0]}_std_{unit}": f"{off.std():.2f}", f"{name.split('_')[0]}_max_{unit}":
                    f"{abs(off).max():.2f}"}
        rows.append(row)
    write(out / "boards.csv", rows)


def fall(x, drop=20):
    """Seconds from the highest 50 ms average to 20 dB below it."""
    n = RATE // 20
    power = np.convolve((x ** 2).sum(1), np.ones(n) / n, "valid")[::RATE // 100]
    top = power.argmax()
    below = np.nonzero(power[top:] < power[top] / 10 ** (drop / 10))[0]
    return below[0] / 100 if len(below) else float("nan")


def leak(old, out):
    keys = [36, 43, 48, 50, 55, 57, 60, 62, 64, 66, 67, 69, 72, 76, 79, 84, 88, 91, 96]
    runs = [("I-086", old, ())] + [(s, ROOT, ("--leak", s)) for s in ("1", "0.8", "0.6", "0.4", "0.3", "0.2", "0.1")]
    jobs = [(r, part) for r in runs for part in range(2)]
    got = together(lambda j: [fall(x) for x in play(j[0][1], "piano", [(k, 75) for k in keys[j[1]::2]], 9, 8.5,
                                                    j[0][2])], jobs)
    rows = []
    for i, k in enumerate(keys):
        row = dict(key=k, upright_s=WOGRAM.get(k, ""))
        for j, (name, *_) in enumerate(runs):
            row[f"{name}_s" if name == "I-086" else f"leak_{name}_s"] = f"{got[2 * j + i % 2][i // 2]:.2f}"
        rows.append(row)
    write(out / "leak.csv", rows)


def highest(x, key):
    """Highest partial within 60 dB of the strongest one, in kHz, over the first 0.3 s."""
    hz, power = spectrum(x, .3)
    first = 440 * 2 ** ((key - 69) / 12)
    b = min(np.exp(.0926 * key - 13.64), .016) + np.exp(-.0847 * key - 6.1)
    n = np.arange(1, 400)
    n = n[n * first * np.sqrt((1 + b * n * n) / (1 + b)) < 15000]
    at = n * first * np.sqrt((1 + b * n * n) / (1 + b))
    peaks = np.array([power[(hz > f - first / 3) & (hz < f + first / 3)].max() for f in at])
    return at[peaks > peaks.max() * 1e-6].max() / 1000


def felt(old, out):
    keys, speeds = [36, 48, 60, 72, 84, 96], [30, 50, 75, 100, 120]
    runs = [("I-086", old, ())] + [(s, ROOT, ("--hard", s)) for s in ("1", "2", "4", "6", "8", "12", "16")]
    notes = [(k, v) for k in keys for v in speeds]
    got = together(lambda r: play(r[1], "piano", notes, 1.5, 1.1, ("--resonance", "0", *r[2])), runs)
    rows = []
    for (name, *_), sounds in zip(runs, got):
        for (k, v), x in zip(notes, sounds):
            hz, power = spectrum(x, .3)
            part = lambda a, b: 10 * np.log10(power[(hz >= a) & (hz < b)].sum() / power[(hz >= 20) & (hz < 20000)].sum())
            rows.append(dict(felt=name, key=k, velocity=v, highest_partial_khz=f"{highest(x, k):.2f}",
                             from_2_to_4_khz_db=f"{part(2000, 4000):.1f}", from_4_to_8_khz_db=f"{part(4000, 8000):.1f}"))
    write(out / "felt.csv", rows)


def slips(name, every, options=()):
    low, high = BOWED[name]
    text = subprocess.run([*program(ROOT, name), "slips", str(low), str(high), str(every), *options], check=True,
                          capture_output=True, text=True).stdout
    return list(csv.DictReader(text.splitlines()))


def bows(old, out):
    """Every key of the bowed instruments at five forces. The I-086 values run in the new program without `even`."""
    jobs = [(w, n) for n in BOWED for w in ("before", "after")]
    got = together(lambda j: slips(j[1], 1, ("--hands", "0", *BEFORE[j[1]].split()) if j[0] == "before" else ()), jobs)
    write(out / "bows.csv", [dict(instrument=n, version=w, **r) for (w, n), rows in zip(jobs, got) for r in rows])


def search(old, out):
    """The same 30 random ways to bow for all six instruments, on every fourth key. Speed and start scale I-086."""
    draw, ways = random.Random(89), []
    for _ in range(30):
        press, beta = draw.uniform(.27, .5), draw.uniform(.105, .155)
        ways.append((dict(press0=press, press1=press * draw.uniform(1, 1.5), beta0=beta, beta1=beta * draw.uniform(.8, 1.05),
                          nip=draw.uniform(-.4, .2), grit=draw.choice([.2, .3])), draw.uniform(.6, 1), draw.uniform(.6, 1.4)))

    def one(job):
        name, (values, fast, slow) = job
        was = {a: float(b) for a, b in (w.split("=") for w in BEFORE[name].split())}
        values = values | dict(speed1=was["speed1"] * fast, start0=was["start0"] * slow, start1=was["start1"] * slow)
        words = [f"{a}={b:.4f}" for a, b in values.items()]
        got = slips(name, 4, ("--hands", "0", *words))
        good = [abs(float(r["slips_per_period"]) - 1) <= .1 and float(r["regular"]) >= .9 for r in got]
        wait = [float(r["settle_ms"] or 600) for r in got]
        return dict(instrument=name, **dict(w.split("=") for w in words), regular=f"{np.mean(good):.3f}",
                    settle_median_ms=f"{np.median(wait):.1f}")

    write(out / "bow_search.csv", together(one, [(n, w) for n in BOWED for w in ways]))


if __name__ == "__main__":
    globals()[sys.argv[1]](Path(sys.argv[2]).resolve(), Path(sys.argv[3]) if len(sys.argv) > 3 else HERE)
