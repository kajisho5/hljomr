"""Measure isolated notes. No audio is written to disk."""

import csv
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "registers1518"))
from survey import review, run


def db(x):
    return 10 * np.log10(np.maximum(1e-20, x))


def pitch(y, rate, f, b, e):
    x = y[round(b * rate / 1000) : round(e * rate / 1000)]
    assert len(x) == round((e - b) * rate / 1000)
    n = 131072
    sp = np.sum(
        abs(np.fft.rfft(x * np.hanning(len(x))[:, None], n, axis=0)) ** 2, axis=1
    )

    def peak(h):
        p = n / rate * h
        half = max(2.0, p * 0.041)
        left = round(p - half)
        right = round(p + half) + 1
        i = left + sp[left:right].argmax()
        u, z, t = db(sp[i - 1 : i + 2])
        delta = (u - t) / 2 / (u + t - 2 * z) if 2 * z > u + t else 0
        hz = (i + delta) * rate / n
        return hz, 1200 * np.log2(hz / h), z, min(i - left, right - i - 1)

    m, c, q, d = peak(f)
    _, c2, q2, _ = peak(2 * f)
    _, _, q3, _ = peak(3 * f)
    return [m, c, c2, q - max(q2, q3), d]


def reference(pair):
    k, v = pair
    i = round(float(valid[pair]["start"]) * 44.1)
    x = review.original(k, v)[i:, None]
    return [k, v, *pitch(x, 44100, 440 * 2 ** ((k - 69) / 12), 50, 1140)]


def analyze(y, k, v, a):
    f = a * 2 ** ((k - 69) / 12)
    ch = int(k >= 60)

    def power(x, b, e):
        return db(np.mean(x[b * 48 : e * 48] ** 2))

    def stats(x):
        y0 = x[: 480 * 48]
        freq = np.fft.rfftfreq(len(y0), 1 / 48000)
        s = abs(np.fft.rfft(y0, axis=0)) ** 2
        return [
            power(x, 0, 30),
            power(x, 20, 180),
            power(x, 180, 450),
            power(x, 0, 450),
            power(x, 0, 1100),
            db(s[(freq >= 2000) & (freq <= 5000)].sum() / s.sum()),
            db(s[freq >= f * 1.5].sum() / s.sum()),
        ]

    return [
        a,
        v,
        k,
        f,
        *pitch(y, 48000, f, 50, 1140),
        *pitch(y, 48000, f, 30, 475)[:2],
        *pitch(y, 48000, f, 495, 1140)[:2],
        *stats(y),
        *stats(y[:, ch]),
    ]


def batch(group):
    out = run.capture(
        (
            model,
            450,
            [
                [0, key, vel, 1, 1, 1, -1, 0, hz if hz == 442 else 0]
                for key, vel, hz in group
            ],
        )
    )
    return [analyze(y.astype(float), *p) for y, p in zip(out, group, strict=True)]


if __name__ == "__main__":
    model = sys.argv[1]
    if model == "ref":
        review.folder = Path(sys.argv[2])
        valid = review.reliable()
        out = csv.writer(sys.stdout, lineterminator="\n")
        out.writerow(["k", "v", "peak", "cents", "h2", "h1rel", "dist"])
        with ThreadPoolExecutor(3) as pool:
            for row in pool.map(reference, sorted(valid)):
                out.writerow(np.round(row, 6))
        sys.exit()
    run.wasm, run.capsule = sys.argv[2:]
    settings = {
        "1527": [(440, 76), (440, 38), (440, 115), (442, 76)],
        "1531": [(440, 76), (440, 38), (440, 115), (442, 76)],
        "1750": [(440, 76), (440, 38), (440, 115), (442, 76)],
        "1400": [(440, 76)],
    }[model]
    cols = [
        "tune",
        "v",
        "k",
        "target",
        "peak",
        "cents",
        "h2",
        "h1rel",
        "dist",
        "earlyHz",
        "early",
        "lateHz",
        "late",
    ]
    for pre in ["lr", "one"]:
        cols.extend(
            pre + t for t in ["tap", "rms", "tail", "body", "long", "ear", "upper"]
        )
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(cols)
    keys = range(21, 109) if model in ("1531", "1750") else range(108, 20, -1)
    pairs = [(k, v, hz) for hz, v in settings for k in keys]
    with ThreadPoolExecutor(3) as pool:
        for rr in pool.map(batch, [pairs[i : i + 8] for i in range(0, len(pairs), 8)]):
            out.writerows(np.round(rr, 6))
            sys.stdout.flush()
