"""Separate the D6 second-partial band from the entire high-frequency ratio."""

import csv
import subprocess
import sys
from pathlib import Path

import numpy as np
from search import grid

# Import the shared measurement helpers after search has set the study path.
sys.path.insert(0, str(grid.root.parent / "decay"))

from run import LAYERS, NAMES, reliable


def extract(x, rate, start):
    f = 440 * 2 ** (17 / 12)
    n = round(0.16 * rate)
    for t in [20, 100, 200, 320, 440, 880]:
        a = round((start + t) * rate / 1000)
        p = abs(np.fft.rfft(x[a : a + n].astype(float) * np.hanning(n), rate)) ** 2

        def power(lo, hi, p=p):
            return 10 * np.log10(max(1e-30, p[round(lo) : round(hi)].sum()))

        low, high = power(0.96 * f, 1.06 * f), power(1.94 * f, 2.08 * f)
        if t == 20:
            base = low

        def peak(m, p=p):
            return (
                round(0.97 * f * m)
                + p[round(0.97 * f * m) : round(1.04 * f * m)].argmax()
            )

        yield [
            t,
            peak(1),
            peak(2),
            *np.round(
                [low - base, high - base, high - low, power(1.5 * f, 20000) - low], 4
            ),
        ]


if __name__ == "__main__":
    grid.wasm, grid.mic, lib = sys.argv[1:]
    ref = reliable()
    w = csv.writer(sys.stdout, lineterminator="\n")
    w.writerow(
        [
            "model",
            "v",
            "ms",
            "peak1_hz",
            "peak2_hz",
            "first_db",
            "second_db",
            "second_ratio",
            "upper_ratio",
        ]
    )
    for v in [38, 76, 115]:
        path = Path(lib) / f"Piano.{LAYERS[v]}.{NAMES[86 % 12]}6.aiff"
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
        x = np.frombuffer(raw, "<f4").reshape(-1, 2)[:, 1]
        for r in extract(x, 44100, float(ref[86, v]["start"])):
            w.writerow(["recorded", v, *r])
        models = [1300, 1400]
        for model, y in zip(
            models, grid.pickup(grid.takes([[m, None, [86], v, None] for m in models]))
        ):
            x = y[:, 1].astype(float)
            for r in extract(x, 48000, grid.inspect(x, 48000, 86)[9]):
                w.writerow([model, v, *r])
