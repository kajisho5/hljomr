"""Worst local fall (600 ms) in 100 ms power; check for displaced rather
than resolved cancellation. Only for 48 kHz, 5 s held notes at 150 ms."""
import csv
import sys
from pathlib import Path
import numpy as np
from scipy.signal import butter, sosfiltfilt


def dips(x, key):
    assert x.shape == (288000, 2)
    rows = []
    f0 = 440 * 2**((key-69)/12)
    for h in range(1, 5):
        f = h * f0
        sos = butter(4, [f-25, f+25], fs=48000, btype='bandpass', output='sos')
        y = sosfiltfilt(sos, x, axis=0)
        p = np.mean(y.reshape(-1, 480, 2)**2, axis=(1, 2))
        # First centre at pre-roll + 0.10 s, last at pre-roll + 4.50 s.
        db = 10*np.log10(np.maximum(1e-28, np.convolve(p, np.ones(10)*.1, 'valid')[20:461]))
        windows = np.lib.stride_tricks.sliding_window_view(db, 61)
        fall = windows[:, 0] - windows.min(axis=1)
        i = np.argmax(fall)
        rows.append(dict(h=h, at3s=fall[290], worst=fall[i],
                         start=.1+i*.01, end=.1+(i+np.argmin(windows[i]))*.01,
                         p90=np.percentile(fall, 90)))
    return rows


if __name__ == '__main__':
    data = [dict(path=Path(f).stem, **r) for f in sys.argv[2:] for r in
            dips(np.fromfile(f, '<f4').astype(float).reshape(-1, 2), int(sys.argv[1]))]
    out = csv.DictWriter(sys.stdout, fieldnames=data[0], lineterminator='\n')
    out.writeheader()
    out.writerows(data)
