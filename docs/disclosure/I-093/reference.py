"""Measure the partials of real wind instruments and turn them into examples for the search.

python3 reference.py measure [NAME ...]      download the recordings, write measured.csv (or print it for NAME)
python3 reference.py examples IN OUT         examples: measured.csv where it exists, else the I-077 file in IN

The recordings are those of the Electronic Music Studios, University of Iowa
(https://theremin.music.uiowa.edu/MIS.html). Its page says that they "may be downloaded and used
for any projects, without restrictions". Only numbers are kept. No audio is stored.
Needs numpy and soundfile."""
import csv
import io
import pathlib
import re
import sys
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor

import numpy as np

HERE = pathlib.Path(__file__).parent
SITE = "https://theremin.music.uiowa.edu/"
STEPS = {"C": 0, "Db": 1, "D": 2, "Eb": 3, "E": 4, "F": 5, "Gb": 6, "G": 7, "Ab": 8, "A": 9, "Bb": 10, "B": 11}
PAGES = {
    "flute": "flute", "alto-flute": "altoflute", "bass-flute": "bassflute", "oboe": "oboe",
    "eb-clarinet": "Ebclarinet", "clarinet": "Bbclarinet", "bass-clarinet": "bassclarinet", "bassoon": "bassoon",
    "soprano-saxophone": "sopranosaxophone", "alto-saxophone": "altosaxophone", "horn": "Frenchhorn",
    "trumpet": "Bbtrumpet", "trombone": "tenortrombone", "bass-trombone": "basstrombone", "tuba": "tuba",
}
# Instruments without a recording take the values at the same place in the range of a near relative.
NEAR = {
    "piccolo": "flute", "english-horn": "oboe", "oboe-damore": "oboe", "contrabassoon": "bassoon",
    "contrabass-clarinet": "bass-clarinet", "tenor-saxophone": "alto-saxophone",
    "baritone-saxophone": "alto-saxophone", "cornet": "trumpet", "flugelhorn": "horn",
    "piccolo-trumpet": "trumpet", "alto-trombone": "trombone", "sousaphone": "tuba", "euphonium": "tuba",
    "baritone-horn": "trombone", "wagner-tuba": "horn",
}
HEAD = ["instrument", "file", "strength", "key"] + [f"partial{i}_db" for i in range(1, 13)] + ["above4k_db", "above8k_db"]


def hertz(key):
    return 440 * 2 ** ((key - 69) / 12)


def range_of(name):
    keys = [12 * (int(o) + 1) + STEPS[a] for a, o in re.findall(r"(Db|Eb|Gb|Ab|Bb|[A-G])(\d)", name)]
    return min(keys), max(keys)


def tone(s, rate, low, high):
    """Key, partials 1 to 12 against the strongest, and the energy above 4 and 8 kHz against all of it."""
    n = len(s)
    size = abs(np.fft.rfft(s * np.blackman(n), 4 * n))
    at = np.fft.rfftfreq(4 * n, 1 / rate)

    def peaks(hz, width):
        return np.array([size[max(0, i - width) : i + width + 1].max() for i in np.round(hz / at[1]).astype(int)])

    best = (-1, 0)
    for key in np.arange(low - 0.6, high + 0.61, 0.1):
        hz = hertz(key)
        line = hz * np.arange(1, 13)
        line = line[line < min(9000, rate / 2.3)]
        width = max(1, int(hz * 0.012 / at[1]))
        # Size on the partials minus size halfway between them, so that an octave is not mistaken.
        fit = (np.sqrt(peaks(line, width)) - np.sqrt(peaks(line - hz / 2, width))).sum()
        if fit > best[0]:
            best = (fit, key)
    hz = hertz(best[1])
    part = [
        size[(at > f * 0.985 - 4) & (at < f * 1.015 + 4)].max() if f < rate / 2.3 else 1e-9
        for f in hz * np.arange(1, 13)
    ]
    power = size**2
    above = [10 * np.log10(power[at > c].sum() / power[at > 40].sum() + 1e-9) for c in (4000, 8000)]
    return best[1], list(20 * np.log10(np.array(part) / max(part) + 1e-6)) + above


def cut(x, rate, loud, on, low, high):
    """One row for every stretch of sound longer than half a second."""
    out, i = [], 0
    while i < len(on):
        if not on[i]:
            i += 1
            continue
        j = i
        while j < len(on) and on[j]:
            j += 1
        a = int((i * 0.01 + 0.25) * rate)
        b = min(int((j * 0.01 - 0.15) * rate), a + int(0.7 * rate))
        if (j - i) * 0.01 > 0.5 and b - a > 0.15 * rate:
            sides = [tone(x[a:b, c], rate, low, high) for c in range(x.shape[1])]
            if all(abs(s[0] - sides[0][0]) < 0.4 for s in sides):
                out.append((sides[0][0], np.mean([s[1] for s in sides], 0)))
        i = j
    return out


def notes(link):
    """All notes of one file. The threshold between notes is lowered until the named range is complete."""
    import soundfile

    name = urllib.parse.unquote(link).split("/")[-1]
    data = urllib.request.urlopen(SITE + urllib.parse.quote(urllib.parse.unquote(link)), timeout=120).read()
    x, rate = soundfile.read(io.BytesIO(data), always_2d=True)
    low, high = range_of(name)
    w = int(0.01 * rate)
    loud = 10 * np.log10((x[: len(x) // w * w] ** 2).sum(1).reshape(-1, w).mean(1) + 1e-12)
    loud = np.convolve(loud, np.ones(5) / 5, "same")
    best = []
    for drop in (28, 20, 14, 10):
        out = cut(x, rate, loud, loud > np.percentile(loud, 97) - drop, low, high)
        if len(best) < len(out) <= high - low + 2:
            best = out
        if len(best) >= high - low + 1:
            break
    return name, best


def measure(name):
    page = urllib.request.urlopen(f"{SITE}MIS{PAGES[name]}.html", timeout=60).read().decode("utf8", "replace")
    links = list(dict.fromkeys(re.findall(r'href="([^"]+\.aiff?)"', page)))
    links = [l for l in links if re.search(r"\.(pp|mf|ff)\.", l) and not re.search(r"(?<!no)(?<!non)vib\.", l, re.I)]
    for link in links:
        file, rows = notes(link)
        for key, values in rows:
            yield [name, file, re.search(r"\.(pp|mf|ff)\.", file)[1], f"{key:.1f}"] + [f"{v:.1f}" for v in values]


def examples(source, target):
    rows = list(csv.DictReader(open(HERE / "measured.csv")))
    target.mkdir(parents=True, exist_ok=True)

    def keys(path):
        k = [int(line.split()[1]) for line in open(path)]
        return min(k), max(k)

    for path in sorted(source.glob("*.txt")):
        near = path.stem if path.stem in PAGES else NEAR.get(path.stem)
        if not near:
            (target / path.name).write_text(path.read_text())
            continue
        low, high = keys(path)
        a, b = keys(source / f"{near}.txt")

        def at(strength, key):
            """Mean power of the three nearest notes, so that the quirk of one note is not copied."""
            part = [r for r in rows if r["instrument"] == near and r["strength"] == strength]
            part = sorted(part, key=lambda r: abs(float(r["key"]) - key))[:3]
            weight = [1 / (1 + abs(float(r["key"]) - key)) for r in part]
            tone = [[10 ** (float(r[c]) / 20) for c in HEAD[4:16]] + [10 ** (float(r[c]) / 10) for c in HEAD[16:]] for r in part]
            return np.average(tone, 0, weight)

        lines = []
        for key in range(low, high + 1):
            place = key if near == path.stem else a + (key - low) * (b - a) / max(1, high - low)
            pp, mf, ff = (at(s, place) for s in ("pp", "mf", "ff"))
            for i, t in enumerate((pp, mf, np.sqrt(mf * ff), ff)):
                db = [*20 * np.log10(t[:12] / t[:12].max()), *10 * np.log10(t[12:])]
                lines.append(f"{i} {key} " + " ".join(f"{v:.1f}" for v in db))
        (target / path.name).write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    if sys.argv[1:2] == ["examples"]:
        examples(pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3]))
    elif sys.argv[1:2] == ["measure"]:
        few = sys.argv[2:]
        with ThreadPoolExecutor(2) as pool, open(HERE / "measured.csv", "w", newline="") if not few else sys.stdout as f:
            out = csv.writer(f, lineterminator="\n")
            out.writerow(HEAD)
            for part in pool.map(lambda n: list(measure(n)), few or PAGES):
                out.writerows(part)
    else:
        sys.exit(__doc__)
