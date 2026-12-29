"""Fundamental envelopes. A valley requires a fall and a recovery."""

import csv
import json
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from measure_c5 import review, run

times = range(100, 2101, 25)


def envelope(x, rate, k, ms):
    n = round(rate * 0.100)
    window = np.hanning(n)
    onset = round(rate * ms / 1000)
    f = 440 * 2 ** ((k - 69) / 12)
    freq = np.fft.rfftfreq(n, 1 / rate)
    ix = (freq > f * 0.955) & (freq < f * 1.055)

    def energy(start):
        s = np.fft.rfft(window * x[start : start + n])
        return np.sum(abs(s[ix]) ** 2)

    bg = [energy(j - n) for j in range(onset - round(0.02 * rate), n - 1, -n)][:4]
    levels = np.asarray(
        [energy(onset + round(t * rate / 1000) - n // 2) for t in times]
    )
    db = 10 * np.log10(np.maximum(levels, 1.0e-25) / levels[0])
    floor = (
        round(float(10 * np.log10(max(np.median(bg), 1.0e-25) / levels[0])), 4)
        if bg
        else ""
    )
    return [floor, *np.round(db, 4)]


def measure(job):
    label, model, split, pairs = job
    data = run.capture((model, 900, [[0, k, v, 1, split, 1, -1] for k, v in pairs]))
    out = []
    for (k, v), y in zip(pairs, data, strict=True):
        x = y[:, 1].astype(float)
        start = run.inspect(x, 48000, k)[9]
        out.append([label, k, v, *envelope(x, 48000, k, start)])
    return out


if __name__ == "__main__":
    run.wasm, src, folder = sys.argv[1:]
    review.folder = Path(folder)
    src = Path(src).resolve()
    valid = review.reliable()
    pairs = [(k, v) for k in range(69, 76) for v in (38, 76, 115)]
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(["model", "key", "v", "floor", *[f"t{t}" for t in times]])
    for k, v in pairs:
        out.writerow(
            [
                "ref",
                k,
                v,
                *envelope(review.original(k, v), 44100, k, float(valid[k, v]["start"])),
            ]
        )
    with tempfile.TemporaryDirectory() as temp, ThreadPoolExecutor(3) as pool:
        run.capsule = Path(temp) / "room.cjs"
        source = src.read_text()
        assert "const n = 57600;" in source
        run.capsule.write_text(
            source.replace("const n = 57600;", "const n = 115200;").replace(
                "__dirname", json.dumps(str(src.parent))
            )
        )
        jobs = [
            (label, model, width, pairs[i : i + 7])
            for label, model, width in [
                ("1400", "1400", 1),
                ("1500", "1500", 1),
                ("half", "spacing", 0.5),
                ("double", "spacing", 2),
                ("noThird", "noThird", 1),
                ("triple", "spacing", 3),
            ]
            for i in range(0, len(pairs), 7)
        ]
        for result in pool.map(measure, jobs):
            out.writerows(result)
            sys.stdout.flush()
