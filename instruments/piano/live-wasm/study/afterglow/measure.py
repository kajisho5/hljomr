"""Isolated notes only. Characterize the central and upper registers without
matching the tail to microphone bias or a room noise floor."""
import sys
import csv
from pathlib import Path

import numpy as np

root = Path(__file__).resolve().parent
sys.path.insert(0, str(root.parent / "deadline"))
from listen import NOTES, db, local, measure, spectrum, start_index, timing

HEADER = ("source key v f1 f2 stretch prominence upper h2 h3_6 attack body late tail "
          "fund200 fund440 fund880 low880 second440 center880").split()


def inspect(x, rate, key):
    f = 440 * 2 ** ((key - 69) / 12)
    pos = start_index(x, rate, f)
    a, b, c, d = [spectrum(x, rate, pos, offset) for offset in (.02, .2, .44, .88)]
    def band(z, lo, hi):
        return z[round(lo*f):round(hi*f)]
    def peak(lo, hi):
        return round(lo*f) + np.argmax(band(a, lo, hi))
    f1, f2 = peak(.96, 1.06), peak(1.93, 2.19)
    contrast = db(a[f2]/max(1e-15, np.median(band(a, 1.72, 2.4))))
    stretch = 1200*np.log2(f2/(2*f1))
    ref = np.linalg.norm(band(a, .96, 1.06))
    def level(z):
        return db(np.linalg.norm(z)/ref)
    def centered(t):
        i = pos + round(t*rate)
        y = x[i:i+round(.16*rate)]
        return np.linalg.norm(y-y.mean())
    return np.round([f1, f2, stretch, contrast, *measure(x,rate,key)[3:6],
                     *timing(x,rate,key)[:4],
                     *[level(band(y,.96,1.06)) for y in (b,c,d)],
                     level(d[35:round(f*.85)]), level(band(c,1.93,2.19)),
                     db(centered(.88)/centered(.02))], 3)


if __name__ == "__main__":
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(HEADER)
    for arg in sys.argv[1:]:
        label, path = arg.split("=", 1)
        ref = label in ("Iowa", "opposite")
        if not ref:
            raw = np.fromfile(path, "<f4").reshape(len(NOTES),57600,3)
        for i, (k, v) in enumerate(NOTES):
            if k < 48:
                continue
            if ref:
                channel = int((k >= 60) != (label == "opposite"))
                x = local(Path(path), k, v)[:,channel]
            else:
                x = raw[i].sum(-1).astype(float)
            out.writerow([label, k, v, *inspect(x, 44100 if ref else 48000, k)])
