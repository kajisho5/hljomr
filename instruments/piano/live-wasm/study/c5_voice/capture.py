"""C5 comparison. Keep only spectral and envelope measurements."""

import csv
import json
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "c5"))
from beats import envelope, review, run, times
from measure_c5 import characterize


def measure(job):
    label, model, params, pairs = job
    takes = run.capture((model, 900, [[0, k, v, *params, -1] for k, v in pairs]))
    for (k, v), take in zip(pairs, takes, strict=True):
        x = take[:, 1].astype(float)
        m = run.inspect(x, 48000, k)
        a, b = characterize(x, 48000, k, m[9])
        e, r = refs[k, v]
        yield [
            label,
            k,
            v,
            round(float(np.linalg.norm(a - e) / np.sqrt(2)), 7),
            *m[:6],
            *np.round(b[:2] - r[:2], 5),
            *envelope(x, 48000, k, m[9])[1:],
        ]


def batch(job):
    return list(measure(job))


if __name__ == "__main__":
    mode, run.wasm, src, folder = sys.argv[1:]
    review.folder = Path(folder)
    src = Path(src).resolve()
    valid = review.reliable()
    keys = range(69, 76) if mode in ("1509", "1512") else range(71, 74)
    pairs = [(k, v) for k in keys for v in [38, 76, 115]]
    refs = {
        (k, v): characterize(
            review.original(k, v), 44100, k, float(valid[k, v]["start"])
        )
        for k, v in pairs
    }
    if mode == "1506":
        trials = [
            (name + str(g), "materialTrial", (kind, 1, g))
            for name, kind in [("felt", 6), ("bridge", 9)]
            for g in (0.8, 1.2)
        ]
    elif mode == "1511":
        trials = [(m, m, (1, 1, 1)) for m in ("fixed", "bridge", "variable")]
    elif mode == "1512":
        trials = [("1512", "1512", (1, 1, 1))]
    elif mode == "1509":
        trials = [(m, m, (1, 1, 1)) for m in ("1500", "1509")]
    else:
        trials = [
            (a, "voiceTrial", v) for a, v in json.loads(Path(mode).read_text()).items()
        ]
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
            "rms",
            "h2",
            "h3",
        ]
        + [f"t{t}" for t in times]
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
            (*trial, pairs[i : i + 7])
            for trial in trials
            for i in range(0, len(pairs), 7)
        ]
        for rows in pool.map(batch, jobs):
            out.writerows(rows)
            sys.stdout.flush()
