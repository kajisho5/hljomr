"""Render the I-076 piano and measure the output. Usage: python3 measure.py RENDER OUTPUT_DIRECTORY

Writes keys.csv (88 isolated notes) and phrases.csv (four short passages).
The passages are note lists written for this study. No recording is read.
"""
import csv
import hashlib
import random
import subprocess
import sys
from pathlib import Path

import numpy as np

RATE = 48_000
BANDS = [40, 80, 160, 320, 640, 1280, 2560, 5120, 10240, 16000]


def bach():
    """Opening of BWV 846."""
    o, t, q = [], .3, .205
    bars = [(60, 64, 67, 72, 76), (60, 62, 69, 74, 77), (59, 62, 67, 74, 77), (60, 64, 67, 72, 76),
            (60, 64, 69, 76, 81), (60, 62, 66, 69, 74), (59, 62, 67, 74, 79), (59, 60, 64, 67, 72)]
    for b, c in enumerate(bars):
        for h in range(2):
            if h == 0:
                o += [(t, "pedal", 0), (t + .09, "pedal", 127)]
            for i, j in enumerate([0, 1, 2, 3, 4, 2, 3, 4]):
                s = t + i * q + random.gauss(0, .006)
                v = int([62, 56, 54, 58, 64, 52, 55, 58][i] + b * 1.2 + random.gauss(0, 2.5))
                length = (8 - i) * q if i < 2 else q * .95
                o += [(s, "on", c[j], v), (s + length - .01, "off", c[j])]
            t += 8 * q
    for i, (k, v) in enumerate([(36, 60), (48, 56), (64, 52), (67, 54), (72, 62)]):
        o += [(t + i * .02, "on", k, v), (t + 3.2, "off", k)]
    o += [(t, "pedal", 0), (t + .1, "pedal", 127), (t + 3.6, "pedal", 0)]
    return o, t + 5


def satie():
    """Opening of Gymnopedie No. 1."""
    o, t, q = [], .3, .86
    melody = [(78, 1), (81, 1), (79, 1), (78, 1), (73, 1), (71, 1), (73, 1), (74, 1), (69, 3)]
    for b in range(8):
        s = t + b * 3 * q
        o += [(s - .02 if b else s, "pedal", 0), (s + .14, "pedal", 127),
              (s, "on", (43, 38)[b % 2], 50), (s + 2.9 * q, "off", (43, 38)[b % 2])]
        for i, k in enumerate(((59, 62, 66), (57, 61, 66))[b % 2]):
            o += [(s + q + .012 * i, "on", k, 36 + random.randint(-2, 2)), (s + 2.9 * q, "off", k)]
    s = t + 13 * q
    for k, d in melody:
        o += [(s + random.gauss(0, .01), "on", k, random.randint(62, 70)), (s + d * q * .98, "off", k)]
        s += d * q
    return o, t + 24 * q + 3


def chords():
    """Six pedalled chords, each louder than the last."""
    o, t = [], .3
    parts = [(33, (57, 60, 64, 69)), (29, (57, 60, 65, 69)), (36, (55, 60, 64, 72)),
             (31, (55, 59, 62, 71)), (33, (57, 60, 64, 76)), (21, (57, 64, 69, 72, 76, 81))]
    for i, (b, c) in enumerate(parts):
        v, d = 62 + i * 11, 1.5 if i < 5 else 4.5
        o += [(t, "pedal", 0), (t + .1, "pedal", 127)]
        for k in (b, b + 12) + c:
            o += [(t + random.uniform(0, .012), "on", k, min(125, v + random.randint(-4, 4))), (t + d * .9, "off", k)]
        t += d
    return o + [(t, "pedal", 0)], t + 1.2


def scale():
    """Arpeggio from C1 to C8, then middle C at six strengths."""
    o, t = [], .3
    for k in [24, 28, 31, 36, 40, 43, 48, 52, 55, 60, 64, 67, 72, 76, 79, 84, 88, 91, 96, 100, 103, 108]:
        o += [(t, "on", k, 76), (t + .5, "off", k)]
        t += .3
    for v in (25, 45, 65, 85, 105, 124):
        o += [(t + .4, "on", 60, v), (t + 1.1, "off", 60)]
        t += .9
    return o, t + 1.2


def render(binary, folder, name, events, end, *options):
    text = "\n".join(" ".join(map(str, e)) for e in sorted(events + [(end, "end")], key=lambda e: e[0]))
    (folder / f"{name}.txt").write_text(text + "\n")
    wav = folder / f"{name}.wav"
    subprocess.run([binary, folder / f"{name}.txt", wav, *options], check=True, stderr=subprocess.DEVNULL)
    pcm = wav.read_bytes()[44:]
    return np.frombuffer(pcm, "<f4").reshape(-1, 2).astype(float), hashlib.sha256(pcm).hexdigest()


def db(power):
    return 10 * np.log10(power + 1e-20)


def partial(x, hz):
    """Strongest frequency within 60 cents of hz."""
    size = 1 << 19
    s = np.abs(np.fft.rfft(x * np.hanning(len(x)), size))
    a, b = int(hz * 2 ** (-.05) * size / RATE), int(hz * 2 ** .05 * size / RATE) + 2
    return (a + np.argmax(s[a:b])) * RATE / size


def keys(binary, folder):
    step = 3
    events = [e for i in range(88) for e in ((.1 + i * step, "on", 21 + i, 70), (.1 + i * step + 1.6, "off", 21 + i))]
    x, _ = render(binary, folder, "keys", events, 88 * step + .1, "--room", "0", "--resonance", "0")
    rows = []
    for i in range(88):
        note = x[int((.1 + i * step) * RATE):int((.1 + (i + 1) * step) * RATE)]
        mono, hz = note.mean(1), 440 * 2 ** ((i - 48) / 12)
        level = [db((note[int(t * RATE):int((t + .1) * RATE)] ** 2).mean()) for t in (.03, .53, 1.03, 2.6)]
        # Below E2 the fundamental is weak in the radiated sound. Read the second partial there instead.
        n = 2 if i < 19 else 1
        cents = 1200 * np.log2(partial(mono[int(.05 * RATE):int(1.5 * RATE)], n * hz) / (n * hz))
        rows.append(dict(midi=21 + i, partial=n, cents_from_equal_temperament=f"{cents:.1f}", peak=f"{abs(note).max():.5f}",
                         level_db=f"{level[0]:.2f}", fall_first_half_second_db=f"{level[0] - level[1]:.2f}",
                         fall_next_half_second_db=f"{level[1] - level[2]:.2f}",
                         one_second_after_release_db=f"{level[3] - level[2]:.2f}"))
    return rows


def phrases(binary, folder):
    random.seed(3)
    rows = []
    for part in (bach, satie, chords, scale):
        x, digest = render(binary, folder, part.__name__, *part(), "--room", ".6")
        if not np.isfinite(x).all():
            raise SystemExit("Invalid sample in " + part.__name__)
        s = np.abs(np.fft.rfft(x.mean(1))) ** 2
        f = np.fft.rfftfreq(len(x), 1 / RATE)
        level = np.array([db(s[(f >= a) & (f < b)].sum()) for a, b in zip(BANDS, BANDS[1:])])
        row = dict(phrase=part.__name__, seconds=f"{len(x) / RATE:.2f}", peak=f"{abs(x).max():.4f}",
                   rms_db=f"{db((x ** 2).mean()):.2f}", left_right_correlation=f"{np.corrcoef(x.T)[0, 1]:.3f}")
        row |= {f"band_{a}_{b}_db": f"{v:.1f}" for a, b, v in zip(BANDS, BANDS[1:], level - level.max())}
        rows.append(row | dict(float32_pcm_sha256=digest))
    return rows


if __name__ == "__main__":
    out = Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    for name, make in (("keys", keys), ("phrases", phrases)):
        rows = make(sys.argv[1], out)
        with (out / f"{name}.csv").open("w", newline="") as f:
            writer = csv.DictWriter(f, rows[0], lineterminator="\n")
            writer.writeheader()
            writer.writerows(rows)
