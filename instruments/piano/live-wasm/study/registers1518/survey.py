"""Measure isolated strikes with the listening room's close microphone pair."""

import csv
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "c5"))
from beats import review, run
from measure_attack import envelope
from spectra import start_index


def bands(x, r, k):
    f = 440 * 2 ** ((k - 69) / 12)
    i = start_index(x, r, f)

    def spectrum(start, end, resolution=1):
        y = x[i + round(start * r) : i + round(end * r)]
        return abs(np.fft.rfft(y * np.hanning(len(y)), resolution * r)) ** 2

    power = spectrum(0.02, 0.18)
    db = lambda a: 10 * np.log10(np.maximum(a, 1.0e-30))

    def partial(j):
        return power[round((j - 0.16) * f) : round((j + 0.16) * f)].sum()

    h = np.array([partial(j) for j in range(1, 11)])

    def rms(start, end):
        y = x[i + round(start * r) : i + round(end * r)]
        return db(np.mean(y * y))

    early = rms(0.02, 0.18)
    hz = spectrum(0.04, 0.44, 4)
    low = round(4 * f * 0.95)
    peak = (low + hz[low : round(4 * f * 1.05)].argmax()) / 4
    energy = power[round(0.5 * f) : round(4.5 * f)].sum()
    treble = db(power[round(4.5 * f) : 16000].sum() / energy)
    edge = db(power[2100:12000].sum() / power[60:12000].sum())
    return np.round(
        [
            peak,
            early,
            treble,
            edge,
            *db(h[1:] / h[0]),
            *[rms(t, t + 0.16) - early for t in (0.2, 0.44, 0.88)],
        ],
        4,
    ), envelope(x, r, i * 1000 / r)


def measure(job):
    model, pairs = job
    ref = model == "ref"
    takes = (
        [None] * len(pairs)
        if ref
        else run.capture((model, 450, [[0, k, v, 1, 1, 1, -1] for k, v in pairs]))
    )
    out = []
    for (k, v), take in zip(pairs, takes, strict=True):
        x = review.original(k, v) if ref else take[:, int(k >= 60)].astype(float)
        a, b = bands(x, 44100 if ref else 48000, k)
        if ref:
            target[k, v] = b
        dist = np.linalg.norm(b - target[k, v]) / np.sqrt(2) if target else 0
        out.append([model, k, v, *a, round(float(dist), 6)])
    return out


if __name__ == "__main__":
    run.wasm, run.capsule, folder, *models = sys.argv[1:]
    review.folder = Path(folder)
    target = {}
    valid = review.reliable()
    pairs = [(k, v) for v in (76, 38, 115) for k in range(47, 82)]
    if models == ["pickupBand", "bridgeBand"]:
        pairs = [(k, 76) for k in (48, 49, 53, 54, 60, 63, 66, 69, 70, 74, 76, 78)]
    assert all(p in valid for p in pairs)
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(
        [
            "model",
            "key",
            "v",
            "peak",
            "rms",
            "high",
            "edge",
            "h2",
            "h3",
            "h4",
            "h5",
            "h6",
            "h7",
            "h8",
            "h9",
            "h10",
            "body",
            "late",
            "tail",
            "onset",
        ]
    )
    with ThreadPoolExecutor(3) as pool:
        for model in ["ref", *models]:
            for group in pool.map(
                measure, [(model, pairs[i : i + 6]) for i in range(0, len(pairs), 6)]
            ):
                if model != "ref" or "1512" in models:
                    writer.writerows(group)
                sys.stdout.flush()
