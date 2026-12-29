"""EXP1504. Compare the attack and decay of A4 through D#5 in memory."""

import csv
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

study = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(study / "treble_p0"))
from measure_attack import envelope, review, run


def characterize(x, rate, k, start):
    f = 440 * 2 ** ((k - 69) / 12)
    i = round(rate * start / 1000)

    def band(t):
        m = i + round(rate * t / 1000)
        y = x[m : m + round(rate * 0.16)]
        s = abs(np.fft.rfft(y * np.hanning(len(y)), rate)) ** 2
        return np.maximum(
            1.0e-24,
            [s[round(f * n * 0.96) : round(f * n * 1.06)].sum() for n in (1, 2, 3)],
        )

    first, middle, tail = [band(t) for t in (20, 440, 880)]
    return envelope(x, rate, start), 10 * np.log10(
        np.r_[first[1:] / first[0], middle / first, tail / first]
    )


def measure(model):
    rows = [[0, k, v, 1, 1, 1, -1] for k, v in keys]
    values = []
    for (k, v), pair in zip(keys, run.capture((model, 450, rows)), strict=True):
        x = pair[:, 1].astype(float)
        metrics = run.inspect(x, 48000, k)
        a, b = characterize(x, 48000, k, metrics[9])
        e, r = refs[k, v]
        values.append(
            [
                model,
                k,
                v,
                round(float(np.linalg.norm(a - e) / np.sqrt(2)), 7),
                *metrics[:5],
                *np.round(b - r, 5),
            ]
        )
    return values


if __name__ == "__main__":
    run.wasm, run.capsule, folder = sys.argv[1:]
    review.folder = Path(folder)
    valid = review.reliable()
    keys = [(k, v) for k in range(69, 76) for v in (38, 76, 115)]
    refs = {
        (k, v): characterize(
            review.original(k, v), 44100, k, float(valid[k, v]["start"])
        )
        for k, v in keys
    }
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(
        [
            "model",
            "key",
            "v",
            "distance",
            "upper",
            "attack",
            "body",
            "late",
            "tail",
            "h2",
            "h3",
            "f440",
            "h2_440",
            "h3_440",
            "f880",
            "h2_880",
            "h3_880",
        ]
    )
    with ThreadPoolExecutor(3) as pool:
        for block in pool.map(
            measure,
            ["1400", "1500", "noMiddle", "noThirdTrim", "noSecondTrim", "noQuiet"],
        ):
            out.writerows(block)
            sys.stdout.flush()
