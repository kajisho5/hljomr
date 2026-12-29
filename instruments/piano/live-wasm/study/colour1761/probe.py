"""Measure four windows per strike, from a fresh 48 kHz engine each time."""
import csv
import subprocess
import sys

import numpy as np

WINDOWS = [(0, 65), (80, 240), (350, 650), (750, 1000)]
RATE = 48000
N = 16384
FREQ = np.fft.rfftfreq(N, 1 / RATE)
STEREO = np.array([[1, .68], [.68, 1], [.86, .86]])


def analyse(x, key, velocity):
    hz = 440 * 2 ** ((key - 69) / 12)
    row = [key, velocity]
    level = np.abs(x).max(axis=1)
    onset = np.flatnonzero(level > level.max() * .01)[0]
    for start, end in WINDOWS:
        a = x[onset + start * 48:onset + end * 48]
        assert len(a) == (end - start) * 48
        w = np.hanning(len(a))
        p = np.abs(np.fft.rfft(a * w[:, None], N, axis=0)) ** 2
        p = p.sum(axis=1) / N / np.sum(w * w)

        def band_db(order, width):
            return 10 * np.log10(max(p[abs(FREQ / hz - order) < width].sum(), 1e-18))

        fund = band_db(1, .075)
        row.extend([round(fund, 2), round(band_db(2, .18) - fund, 2)])
    return row


def run(exe, profile, filename):
    cases = [(k, v) for k in [*range(77, 109), 60, 71] for v in (38, 76, 115)]
    inputs = ''.join(f'{k} {v}\n' for k, v in cases).encode()
    data = subprocess.check_output([exe, profile], input=inputs)
    signals = np.frombuffer(data, '<f4').reshape(len(cases), 50400, 3)
    assert np.isfinite(signals).all()
    with open(filename, 'w', newline='') as f:
        w = csv.writer(f, lineterminator='\n')
        w.writerow(['key', 'v'] + [f'{c}_{t}' for t, _ in WINDOWS for c in ['fund_db', 'p2_dbc']])
        for (k, v), signal in zip(cases, signals):
            w.writerow(analyse(signal @ STEREO, k, v))


if __name__ == '__main__':
    run(*sys.argv[1:])
