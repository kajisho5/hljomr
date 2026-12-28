"""Isolated keys only. Ratios relative to the fundamental, no amplitude matching."""
from pathlib import Path
import sys
import subprocess

import numpy as np
from scipy.signal import butter, sosfilt

GRID = [21, *range(24, 109, 6)]
FINAL = [k for c in range(24, 108, 12) for k in (c+5, c+11)]
BLIND = [k for c in range(24, 108, 12) for k in (c+2, c+7)]
EXTRA = [28, 34, 40, 45, 52, 58, 64, 69, 76, 82, 88, 94, 100, 105]
NOTES = [(k, v) for v in [115, 76, 38] for k in GRID + (EXTRA + BLIND + FINAL if v == 115 else [])
         if k != 21 or v == 115]
LAYERS = {115:"ff", 76:"mf", 38:"pp"}
NAMES = "C Db D Eb E F Gb G Ab A Bb B".split()


def local(folder, k, v):
    name = f"Piano.{LAYERS[v]}.{NAMES[k % 12]}{k // 12 - 1}.aiff"
    data = subprocess.check_output(["ffmpeg", "-v", "error", "-i", folder / name,
                                    "-t", "7", "-f", "f32le", "-"])
    return np.frombuffer(data, "<f4").reshape(-1, 2).astype(float)


def start_index(x, rate, f):
    if f < 980:
        # A bass note may have a very weak fundamental. Use the first few
        # partials together, with a longer detector window at the bottom.
        limits = [max(20, .8*f), min(2400, 7*f)]
        n = round(.012*rate)
    else:
        limits = [.93*f, 1.08*f]
        n = round(.003*rate)
    band = butter(4, limits, btype="bandpass", fs=rate, output="sos")
    y = sosfilt(band, x[:5*rate])
    energy = np.convolve(y*y, np.ones(n), "valid")
    return int(np.argmax(energy >= .01*energy.max()))


def spectrum(x, rate, start, offset=.020):
    i = start + round(offset*rate)
    y = x[i:i+round(.16*rate)]
    assert len(y) == round(.16*rate)
    return abs(np.fft.rfft(y*np.hanning(len(y)), rate))


def db(n):
    return 20*np.log10(max(1e-10, n))


def measure(x, rate, k):
    f = 440*2**((k-69)/12)
    start = start_index(x, rate, f)
    a, b, c = [spectrum(x, rate, start, t) for t in [.02, .44, .88]]
    lo, hi = int(f-max(.03*f, 10)), int(f+max(.06*f, 10))
    norm = np.linalg.norm
    ref = norm(a[lo:hi])
    assert ref > 0 and np.isfinite(x).all()
    u, p, q = [min(20000, int(f*n)) for n in [1.5, 2.5, 6.5]]
    return np.round([1000*start/rate, lo+np.argmax(a[lo:hi]), u+np.argmax(a[u:20000]),
                     db(norm(a[u:20000])/ref), db(norm(a[u:p])/ref),
                     db(norm(a[p:q])/ref), db(norm(a[q:20000])/ref) if q < 20000 else np.nan,
                     db(norm(b[lo:hi])/ref), db(norm(c[lo:hi])/ref),
                     db(norm(c[u:20000])/norm(a[u:20000]))], 3)


def render(path, mask, notes):
    raw = subprocess.check_output(["node", Path(__file__).with_name("render.cjs"),
                                   path, str(mask), *[f"{k}/{v}" for k,v in notes]])
    return np.frombuffer(raw,"<f4").reshape(len(notes),57600,3)


HEADER = "source,key,v,start_ms,f0_hz,upper_peak_hz,upper,h2,h3_6,h7_plus,decay440,decay880,upper_decay880"


def report(label, take, k, v, rate):
    print(label, k, v, *measure(take,rate,k), sep=",")


if __name__ == "__main__":
    print(HEADER)
    for key, velocity in NOTES:
        x = local(Path(sys.argv[1]),key,velocity)
        report("Iowa", x[:,int(key>=60)], key, velocity, 44100)
        report("other", x[:,int(key<60)], key, velocity, 44100)
    for label, path, mask in [("250",sys.argv[2],0),("300",sys.argv[3],255)]:
        takes = render(path,mask,NOTES)
        for (key,velocity), x in zip(NOTES,takes):
            report(label,x.sum(-1).astype(float),key,velocity,48000)
