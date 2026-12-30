"""Offline diagnostic bands, stereo 48 kHz. See RESEARCH-09 for scope.
python levels.py MIDI_KEY one.f32 two.f32 ... > levels.csv
Each file must have a strike at 150 ms. Integrate held tones only.
"""
import csv
from pathlib import Path
import sys

import numpy as np
from factor import late


def power(x):
    return 10*np.log10(max(np.mean(x*x), 1e-26))


def measure(x, key):
    assert x.shape == (288000, 2) and np.isfinite(x).all()
    f0 = 440*2**((key-69)/12)
    y = x[7200:]
    initial = y[1440:10560]
    spectrum = np.fft.rfft(initial*np.hanning(len(initial))[:, None], n=48000, axis=0)
    bands = np.sum(abs(spectrum)**2, axis=1)
    body = power(y[1920:4800])
    return dict(onset=power(y[:480])-body, tail=power(y[216000:240000])-body,
                low=10*np.log10(bands[np.arange(len(bands)) < .68*f0].sum()/bands.sum()),
                **{f'H{i}': v for i, v in enumerate(late(x, key), 1)})


if __name__ == '__main__':
    rows = [dict(name=Path(f).stem, **measure(np.fromfile(f, '<f4').astype(float).reshape(-1, 2),
                                            int(sys.argv[1]))) for f in sys.argv[2:]]
    out = csv.DictWriter(sys.stdout, fieldnames=rows[0], lineterminator='\n')
    out.writeheader()
    out.writerows(rows)
