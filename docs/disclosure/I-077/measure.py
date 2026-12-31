"""Render the 99 I-077 instruments and measure the output. Usage: python3 measure.py RENDER OUTPUT_DIRECTORY

Writes instruments.csv: one short passage and one held note for every instrument.
The passages are note lists written for this study. No recording is read.
"""
import csv
import hashlib
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

RATE = 48_000
ROOT = Path(__file__).resolve().parents[3]
DRUMS = ("snare-drum bass-drum orchestral-bass-drum floor-tom tom-tom rototom taiko tsuzumi conga bongos djembe "
         "frame-drum tabla talking-drum tambourine wood-block castanets").split()
STEPS = "conga bongos tabla djembe tom-tom rototom talking-drum taiko".split()
CYMBALS = "crash-cymbal ride-cymbal hi-hat cymbals tam-tam".split()
CHORDS = ("classical-guitar acoustic-guitar electric-guitar ukulele harp harpsichord clavichord clavinet electric-piano "
          "zither pipe-organ reed-organ accordion bandoneon sho vibraphone marimba celesta melodica harmonica lute").split()


def passage(name, base, low, high):
    """Notes as (seconds, length, key, velocity) and the total length."""
    if name == "hi-hat":
        return [(i * .22, .1, base - 2 if i % 8 != 6 else base, 60 + 35 * (i % 2 == 0)) for i in range(20)], 9.5
    if name == "ride-cymbal":
        notes, t = [], 0
        for i in range(20):
            notes.append((t, .1, base, 70 + 30 * (i % 3 == 0)))
            t += [.5, .33, .17][i % 3]
        return notes, 9.5
    if name in CYMBALS:
        return [(t, 2, base, v) for t, v in ((0, 115), (2.4, 80), (4.8, 125))], 9.5
    if name in DRUMS:
        times = [0, .5, .75, 1, 1.5, 1.75, 2, 2.125, 2.25, 2.5, 2.75, 3, 3.5, 3.75, 4, 4.25, 4.5, 4.625, 4.75, 5, 5.5,
                 5.75, 6, 6.5]
        return [(t, .2, base + ([0, 0, 2, 0, -2, 3][i % 6] if name in STEPS else 0), [110, 60, 75, 95, 50, 85][i % 6])
                for i, t in enumerate(times)], 8.5
    if name == "timpani":
        hits = ((0, 0), (.8, -5), (1.6, 0), (2.0, 0), (2.4, 2), (3.2, -5), (4.0, 0))
        return [(t, .7, base + k, [110, 80, 90, 60, 95, 85, 120][i]) for i, (t, k) in enumerate(hits)], 8
    notes, t = [], 0
    lengths = [.5, .5, .5, .9, .45, .45, .45, .45, .9, 1.8]
    for m, length, v in zip([0, 2, 4, 7, 9, 7, 4, 5, 2, 0], lengths, [78, 84, 90, 102, 96, 88, 80, 86, 76, 84]):
        k = base + m
        while k > high:
            k -= 12
        notes.append((t, length * .95, k, v))
        t += length
    if name in CHORDS:
        t = 0
        for chord in ((0, 4, 7), (-3, 0, 4), (-7, -3, 0), (-5, -1, 2)):
            for j, m in enumerate(chord):
                k = base - 12 + m
                while k < low:
                    k += 12
                notes.append((t + j * .02, 1.6, k, 70))
            t += 1.75
    return notes, 9.5


def render(binary, folder, name, tag, notes, end, *options):
    lines = [x for t, length, k, v in notes for x in (f"{t + .05:.4f} on {k} {v}", f"{t + .05 + length:.4f} off {k}")]
    script, wav = folder / f"{name}.{tag}.txt", folder / f"{name}.{tag}.wav"
    script.write_text("\n".join(lines + [f"{end} end"]) + "\n")
    subprocess.run([binary, name, script, wav, *options], check=True, stdout=subprocess.DEVNULL)
    pcm = wav.read_bytes()[44:]
    x = np.frombuffer(pcm, "<f4").reshape(-1, 2).astype(float)
    if not np.isfinite(x).all() or not x.any():
        raise SystemExit("Invalid output from " + name)
    return x, hashlib.sha256(pcm).hexdigest()


def db(x):
    return 10 * np.log10(np.mean(x ** 2) + 1e-12)  # floor at -120 dBFS


def cents(x, key):
    """Offset of the harmonic series that best fits half a second of sound."""
    hz, t = 440 * 2 ** ((key - 69) / 12), np.arange(len(x)) / RATE
    x = x * np.hanning(len(x))
    return max(range(-40, 41), key=lambda c: sum(
        abs(np.dot(x, np.exp(-2j * np.pi * k * hz * 2 ** (c / 1200) * t))) for k in range(1, 7)))


def one(binary, folder, row):
    name, title, base, low, high = row
    base, low, high = int(base), int(low), int(high)
    text = (ROOT / "instruments" / name / "keisan.rs").read_text()
    model = re.search(r"\.\.(pluck|strike|cycle)\(", text)[1]
    x, digest = render(binary, folder, name, "passage", *passage(name, base, low, high))
    spectrum = np.abs(np.fft.rfft(x.mean(1))) ** 2
    centre = np.dot(spectrum, np.fft.rfftfreq(len(x), 1 / RATE)) / spectrum.sum()
    # One note held for two seconds, without the room or added vibrato.
    y, _ = render(binary, folder, name, "note", [(0, 2, base, 90)], 3, "--room", "0",
                  *(("--extra", "0") if model == "cycle" else ()))
    at = lambda a, b: y[int((.05 + a) * RATE):int((.05 + b) * RATE)]
    # Struck sounds have inharmonic partials. Open strings add other pitches.
    pitched = model != "strike" and "open: Open" not in text
    return dict(instrument=name, model=model, base_key=base, low_key=low, high_key=high,
                passage_peak=f"{abs(x).max():.4f}", passage_rms_db=f"{db(x):.2f}", spectral_centre_hz=f"{centre:.0f}",
                note_cents=cents(at(.5, 1.).mean(1), base) if pitched else "",
                note_fall_in_one_second_db=f"{db(at(.1, .3)) - db(at(1.1, 1.3)):.1f}",
                note_change_after_release_db=f"{db(at(2.5, 2.7)) - db(at(1.7, 1.9)):.1f}", float32_pcm_sha256=digest)


if __name__ == "__main__":
    binary, folder = Path(sys.argv[1]).resolve(), Path(sys.argv[2])
    folder.mkdir(parents=True, exist_ok=True)
    listing = subprocess.run([binary, "list"], check=True, capture_output=True, text=True).stdout
    with ThreadPoolExecutor(4) as pool:
        rows = sorted(pool.map(lambda r: one(binary, folder, r.split("\t")), listing.splitlines()),
                      key=lambda r: r["instrument"])
    with open(folder / "instruments.csv", "w", newline="") as f:
        w = csv.DictWriter(f, rows[0], lineterminator="\n")
        w.writeheader()
        w.writerows(rows)
    print(len(rows), "instruments")
