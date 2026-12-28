"""Inspect the bass partial balance without using the weak fundamental."""
from compass import capture, local, read, name
from listen import spectrum, start_index, db
import numpy as np
from pathlib import Path
import sys
import csv


def band(x, rate, key):
    f = 440*2**((key-69)/12)
    a = spectrum(x, rate, start_index(x, rate, f))
    lo, mid = round(1.5*f), round(4.5*f)
    return db(np.linalg.norm(a[mid:20000])/np.linalg.norm(a[lo:mid]))


def scan(lib, stereo):
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(["key","midi","note","Iowa_L","mic_L","diff_L","Iowa_R","mic_R","diff_R"])
    for k in range(21,45):
        a = local(lib,k,115)
        b = stereo[k-21].astype(float)
        values = []
        for side in (0,1):
            ref = band(a[:,side],44100,k)
            mic = band(b[:,side],48000,k)
            values.extend([ref,mic,mic-ref])
        out.writerow([k-20,k,name(k),*np.round(values,3)])


if __name__ == "__main__":
    lib, raw, capsule = sys.argv[1:]
    scan(Path(lib), capture(capsule,read(raw)[:24],"close"))
