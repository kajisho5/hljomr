"""EXP1514. Distinguish damper return from the decay of a held note."""

import csv
import json
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from survey import review, run, start_index


def curve(x, rate, k):
    f = 440 * 2 ** ((k - 69) / 12)
    onset = start_index(x, rate, f)

    def power(ms):
        i = onset + round((ms - 80) * rate / 1000)
        y = x[i : i + round(0.16 * rate)]
        assert len(y) == round(0.16 * rate) and np.isfinite(y).all()
        return np.mean(y * y)

    a = np.array([power(t) for t in times])
    return np.round(10 * np.log10(np.maximum(1e-15, a / a[0])), 4)


def measure(job):
    kind, off, pedal, keys = job
    rows = [
        [0, k, 76, 1, float(kind) if model == "tailSpacing" else 1, 1, off, pedal]
        for k in keys
    ]
    takes = run.capture((model, 900, rows))
    return [
        [model, k, kind, *curve(y[:, 1].astype(float), 48000, k)]
        for k, y in zip(keys, takes, strict=True)
    ]


times = list(range(100, 2101, 100))
if __name__ == "__main__":
    run.wasm, src, folder, model = sys.argv[1:]
    review.folder = Path(folder)
    src = Path(src).resolve()
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(["model", "key", "condition", *[f"t{t}" for t in times]])
    notes = list(range(74, 82))
    if model == "1512":
        for k in notes:
            out.writerow(["ref", k, "held", *curve(review.original(k, 76), 44100, k)])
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
            ("held", -1, 0, notes[:4]),
            ("held", -1, 0, notes[4:]),
            ("pedal", 75, 127, [77, 78, 79]),
            ("released", 75, 0, [77, 78, 79]),
        ]
        if model == "tailSpacing":
            jobs = [(str(q), -1, 0, [77, 78, 79]) for q in (0.6, 0.8, 1.2, 1.5, 2)]
        for group in pool.map(measure, jobs):
            out.writerows(group)
            sys.stdout.flush()
