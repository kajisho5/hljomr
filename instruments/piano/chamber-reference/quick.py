import subprocess as sp
import sys

import numpy as np


def render(k, v, rate, t, trial):
    x = sp.run(
        [sys.argv[1], str(k), str(v), str(rate), str(t), trial],
        check=False,
        capture_output=True,
    )
    if x.returncode != 0:
        raise ValueError((k, v, rate, trial, x.stderr))
    m = [float(i) for i in x.stderr.split(b",")]
    return np.frombuffer(x.stdout, dtype="<f4").reshape(-1, 4), m


def bands(x, sr, f, b, t):
    a = x[round((t - 0.1) * sr) : round((t + 0.1) * sr), :2]
    w = np.hanning(len(a))
    y = np.fft.rfft(a * w[:, None], axis=0)
    e = np.sum(abs(y) ** 2, axis=1)
    hz = np.fft.rfftfreq(len(a), 1 / sr)
    h = np.array(
        [
            np.max(
                e[
                    abs(hz - f * j * ((1 + j * j * b) / (1 + b)) ** 0.5)
                    < min(20, f * 0.36)
                ]
            )
            for j in range(1, 4)
        ]
    )
    return 10 * np.log10(h / (w.sum() ** 2) * 2 + 1e-24), 10 * np.log10(
        e[hz > 1900].sum() / e.sum() + 1e-24
    )
