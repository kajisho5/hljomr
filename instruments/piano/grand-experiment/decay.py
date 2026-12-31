"""EXP-PNO-1840 | fixed drive, five receiver pairs, with/without images.
Run after study.py at 48 kHz. The default MIDI 68 is for the held G#4.
A force norm is a diagnostic, not a measurement of radiated energy.
"""
import csv
from pathlib import Path
import sys
import numpy as np
from observe import render, POSES


def bands(x, key, width):
    n = int(round(48000 * width))
    f = np.fft.rfftfreq(n, 1 / 48000)
    f0 = 440 * 2 ** ((key - 69) / 12)
    result = []
    for t in (.1, 1., 3.):
        i = round((.15 + t) * 48000) - n // 2
        y = x[i:i+n] * np.hanning(n)[:, None]
        power = np.sum(abs(np.fft.rfft(y, axis=0)) ** 2, axis=1)
        result.append([power[abs(f - h * f0) < 25].sum() for h in range(1, 5)])
    values = 10 * np.log10(np.maximum(result, 1e-26))
    return (values[1:] - values[0]).ravel()


def compare(stem, key):
    forces = np.fromfile(str(stem) + '.ports', '<f4').reshape(-1, 10)[:, :8]
    writer = csv.writer(sys.stdout, lineterminator='\n')
    writer.writerow(['pose', 'images', 'ms'] +
                    [f'H{h}_{t}s' for t in (1, 3) for h in range(1, 5)])
    for pose in ('force', *POSES):
        for images in ([False] if pose == 'force' else [True, False]):
            y = forces if pose == 'force' else render(
                stem, pose=pose, lid=images, floor=images)
            for ms in (100, 180):
                writer.writerow([pose, int(images), ms, *bands(y, key, ms / 1000)])


if __name__ == '__main__':
    compare(Path(sys.argv[1]), int(sys.argv[2]) if len(sys.argv) > 2 else 68)
