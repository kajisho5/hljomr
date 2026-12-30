"""Grand field +ledger. Report active-key state and the H3-band incident waves.
python ledger.py STEM.flow 68 [48000] > report.csv
Storage and work are J. H3 columns are shares of incident band power, not J.
"""
from pathlib import Path
import csv
import sys

import numpy as np
from scipy.signal import butter, sosfiltfilt


def report(file, key=68, rate=48000):
    assert 46 <= key <= 84, 'three-wire runs only'
    n = rate // 1000
    raw = np.fromfile(Path(file), dtype=[('x', '<f4', (n, 13)), ('stored', '<f8', 2)])
    x = raw['x'].astype(float).reshape(-1, 13)
    stored = raw['stored']
    work = np.cumsum(x[:, 9:12], axis=0)[n-1::n] / rate
    total = stored.sum(axis=1) + x[n-1::n, 12]
    residual = work[:, 0] - work[:, 1] - work[:, 2] - total
    h3 = 3 * 440 * 2 ** ((key - 69) / 12)
    sos = butter(4, [h3 - 25, h3 + 25], btype='bandpass', fs=rate, output='sos')
    y = sosfiltfilt(sos, x[:, :9], axis=0)
    basis = np.array([[1, 1, 1], [-1, 0, 1], [1, -2, 1]]) / np.sqrt([[3], [2], [6]])
    modes = y[:, :3] @ basis.T
    assert np.allclose((modes**2).sum(axis=1), (y[:, :3]**2).sum(axis=1))
    for t in range(50, len(raw) - 200, 10):
        j = 150 + t - 1
        sl = slice((t+100)*n, (t+200)*n)
        flux = (modes[sl]**2).sum(axis=0)
        axial = (y[sl, 3:9]**2).sum(axis=0)
        yield dict(ms=t, hammer=work[j, 0], bridge=work[j, 1], heat=work[j, 2],
                   contact=x[n*(j+1)-1, 12], vertical=stored[j, 0], lateral=stored[j, 1],
                   unassigned=residual[j], common=flux[0]/flux.sum(), tilt=flux[1]/flux.sum(),
                   bend=flux[2]/flux.sum(), lateral_share=axial[3:].sum()/axial.sum(),
                   incident_h3=flux.sum() / (n * 100))


if __name__ == '__main__':
    rows = list(report(sys.argv[1], *map(int, sys.argv[2:])))
    w = csv.DictWriter(sys.stdout, fieldnames=rows[0], lineterminator='\n')
    w.writeheader()
    w.writerows(rows)
