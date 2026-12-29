"""Inspect the three radiator outputs before the mic rack over a longer hold."""

import csv
import json
import subprocess
import sys
from pathlib import Path

import numpy as np
from scipy.signal import find_peaks

out = csv.writer(sys.stdout, lineterminator="\n")
out.writerow(["k", "n", "peak", "cents", "next_Hz", "next_rel_dB", "rel_H1_dB"])
for k in [*range(21, 37), 44, 45, 48, 57, 58, 59, 60, 69, 72, 79, 80, 81, 84]:
    raw = subprocess.check_output(
        [
            "node",
            Path(__file__).resolve().parents[1] / "decay/strike.cjs",
            sys.argv[1],
            "1527",
            "1500",
        ],
        input=json.dumps([[k, 76, 1, 1, 1, -1]]).encode(),
    )
    x = np.frombuffer(raw, "<f4").reshape(192000, 3)[2400:]
    size = 524288
    sp = np.sum(
        abs(np.fft.rfft(x * np.hanning(len(x))[:, None], size, axis=0)) ** 2, axis=1
    )
    f = 440 * 2 ** ((k - 69) / 12)
    for n in [1, 2, 3, 4]:
        target = f * n
        base = round(size * target / 48000)
        w = round(base * 0.041)
        peaks = find_peaks(sp[base - w : base + w], distance=5)[0] + base - w
        peaks = sorted(peaks, key=lambda i: -sp[i])
        i = peaks[0]
        u, z, t = np.log(sp[i - 1 : i + 2])
        hz = (i + (u - t) / 2 / (u + t - 2 * z)) * 48000 / size
        if n == 1:
            ref = sp[i]
        alt = ["", ""]
        if len(peaks) > 1:
            j = peaks[1]
            alt = [round(j * 48000 / size, 3), round(10 * np.log10(sp[j] / sp[i]), 2)]
        out.writerow(
            [
                k,
                n,
                round(hz, 4),
                round(1200 * np.log2(hz / target), 3),
                *alt,
                round(10 * np.log10(sp[i] / ref), 2),
            ]
        )
