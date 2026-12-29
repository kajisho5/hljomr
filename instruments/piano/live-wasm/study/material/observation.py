"""Early and late spectra plus phase concentration of the first two partials."""

import csv
import subprocess
import sys
from pathlib import Path

import numpy as np
from search import grid

# Import the shared measurement helpers after search has set the study path.
sys.path.insert(0, str(grid.root.parent / "decay"))

from run import LAYERS, NAMES, reliable


def analyse(k, x, r, start):
    f = 440 * 2 ** ((k - 69) / 12)
    n = round(0.16 * r)
    phases = []
    ratios = []
    for t in [20, 100, 200, 320, 440, 560, 680, 800, 880]:
        a = round((start + t) * r / 1000)
        y = x[a : a + n] * np.hanning(n)
        p = abs(np.fft.rfft(y, r)) ** 2

        def energy(i, j, p=p):
            return p[round(i * f) : min(20000, round(j * f))].sum() + 1e-32

        # Follow local peaks. Relative phase at the centre of each window.
        phase = []
        for m in (1, 2):
            lo = round(0.97 * m * f)
            hi = round(1.06 * m * f)
            hz = lo + np.argmax(p[lo:hi])
            phase.append(
                np.angle(
                    y @ np.exp(-2j * np.pi * hz * (np.arange(n) - (n - 1) / 2) / r)
                )
            )
        phases.append(phase[1] - 2 * phase[0])
        ratios.append(
            10 * np.log10(energy(4.5, 8.5) / energy(1.5, 4.5))
            if k < 45
            else 10 * np.log10(energy(1.5, 20000 / f) / energy(0.96, 1.06))
        )
    return np.round([*ratios, abs(np.mean(np.exp(1j * np.array(phases))))], 5)


if __name__ == "__main__":
    grid.wasm, grid.mic, lib = sys.argv[1:]
    ref = reliable()
    w = csv.writer(sys.stdout, lineterminator="\n")
    w.writerow(
        [
            "key",
            "v",
            "source",
            "t20",
            "t100",
            "t200",
            "t320",
            "t440",
            "t560",
            "t680",
            "t800",
            "t880",
            "concentration",
        ]
    )
    for k, v in [
        (22, 115),
        (24, 76),
        (28, 38),
        (28, 115),
        (86, 38),
        (86, 115),
        (91, 38),
        (93, 115),
        (99, 115),
        (104, 115),
        (106, 115),
        (108, 115),
    ]:
        if (k, v) not in ref:
            continue
        path = Path(lib) / f"Piano.{LAYERS[v]}.{NAMES[k % 12]}{k // 12 - 1}.aiff"
        raw = subprocess.check_output(
            [
                "ffmpeg",
                "-v",
                "error",
                "-threads",
                "1",
                "-i",
                path,
                "-t",
                "7",
                "-ac",
                "2",
                "-ar",
                "44100",
                "-f",
                "f32le",
                "-",
            ]
        )
        side = int(k >= 60)
        x = np.frombuffer(raw, "<f4").reshape(-1, 2)[:, side]
        w.writerow([k, v, "recorded", *analyse(k, x, 44100, float(ref[k, v]["start"]))])
        data = grid.pickup(grid.takes([[m, None, [k], v, None] for m in [1300, 1400]]))
        for m, y in zip([1300, 1400], data):
            x = y[:, side].astype(float)
            w.writerow([k, v, m, *analyse(k, x, 48000, grid.inspect(x, 48000, k)[9])])
        sys.stdout.flush()
