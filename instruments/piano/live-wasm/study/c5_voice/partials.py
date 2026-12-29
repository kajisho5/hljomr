"""Short-window harmonic energy and inter-band residual, relative to H1."""

import csv
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "c5"))
from beats import review, run


def levels(x, rate, key, onset):
    f = 440 * 2 ** ((key - 69) / 12)
    for start, length in [(0, 50), (20, 160)]:
        i = round((onset + start) * rate / 1000)
        n = round(rate * length / 1000)
        energy = abs(np.fft.rfft(x[i : i + n] * np.hanning(n), rate)) ** 2
        ratio = np.arange(len(energy)) / f
        power = [energy[abs(ratio - j) <= 0.15].sum() for j in range(1, 11)]
        outside = energy[
            (ratio >= 0.5) & (ratio < 10.5) & (abs(ratio - np.rint(ratio)) > 0.15)
        ].sum()
        assert min(*power, outside) > 0
        yield [
            start,
            length,
            *np.round(10 * np.log10(np.array([*power[1:], outside]) / power[0]), 4),
        ]


def measure(job):
    model, k = job
    velocities = (38, 76, 115)
    takes = run.capture((model, 450, [[0, k, v, 1, 1, 1, -1] for v in velocities]))
    out = []
    for v, take in zip(velocities, takes, strict=True):
        x = take[:, 1].astype(float)
        onset = run.inspect(x, 48000, k)[9]
        out.extend([model, k, v, *r] for r in levels(x, 48000, k, onset))
    return out


if __name__ == "__main__":
    run.wasm, run.capsule, folder = sys.argv[1:]
    review.folder = Path(folder)
    valid = review.reliable()
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(
        [
            "model",
            "key",
            "v",
            "start_ms",
            "length_ms",
            *[f"h{i}" for i in range(2, 11)],
            "residual",
        ]
    )
    for k in (71, 72, 73):
        for v in (38, 76, 115):
            ref = review.original(k, v)
            for r in levels(ref, 44100, k, float(valid[k, v]["start"])):
                out.writerow(["ref", k, v, *r])
    with ThreadPoolExecutor(3) as pool:
        for rows in pool.map(
            measure,
            [
                (m, k)
                for m in ("1500", "1509", "fixed", "1512", "variable")
                for k in (71, 72, 73)
            ],
        ):
            out.writerows(rows)
