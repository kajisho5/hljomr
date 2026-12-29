"""Strike, partials and late ringing in a single capture per key."""

import csv
import json
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "registers1518"))
from ring import curve
from survey import bands, review, run, start_index


def analyze(x, r, k, ref):
    start = start_index(x, r, 440 * 2 ** ((k - 69) / 12))

    def power(a, b):
        y = x[start + round(a * r / 1000) : start + round(b * r / 1000)]
        return 10 * np.log10(max(np.mean(y * y), 1e-15))

    a, onset = bands(x, r, k)
    distance = np.linalg.norm(onset - bands(ref, 44100, k)[1]) / np.sqrt(2)
    return [
        round(distance, 6),
        *a[:9],
        round(power(0, 30) - power(80, 160), 4),
        *curve(x, r, k),
    ]


def batch(job):
    name, pairs = job
    ref = name == "ref"
    data = (
        [None] * len(pairs)
        if ref
        else run.capture((name, 900, [[0, k, v, 1, 1, 1, -1] for k, v in pairs]))
    )
    out = []
    for (k, v), y in zip(pairs, data, strict=True):
        x = review.original(k, v) if ref else y[:, 1].astype(float)
        out.append(
            [name, k, v, *analyze(x, 44100 if ref else 48000, k, review.original(k, v))]
        )
    return out


if __name__ == "__main__":
    run.wasm, src, folder, model = sys.argv[1:]
    review.folder = Path(folder)
    src = Path(src).resolve()
    pairs = [
        (k, v)
        for v in (
            [76, 38, 115] if model in ("1518", "strong", "light", "1524") else [76]
        )
        for k in range(76, 92)
    ]
    assert set(pairs) <= set(review.reliable())
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(
        [
            "model",
            "key",
            "v",
            "onset",
            "peak",
            "rms",
            "high",
            "edge",
            "h2",
            "h3",
            "h4",
            "h5",
            "h6",
            "tap",
            *[f"t{t}" for t in range(100, 2101, 100)],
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
        for name in ["ref", model] if model == "1518" else [model]:
            for block in pool.map(
                batch, [(name, pairs[i : i + 4]) for i in range(0, len(pairs), 4)]
            ):
                out.writerows(block)
                sys.stdout.flush()
