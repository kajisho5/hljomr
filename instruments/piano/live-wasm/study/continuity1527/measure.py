"""Capture independent strikes using the same microphones as EXP1519."""

import csv
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "registers1518"))
from survey import bands, run


def capture(group):
    data = run.capture((model, 450, [[0, k, v, 1, 1, g, -1] for k, v, g in group]))
    for params, take in zip(group, data, strict=True):
        a, _ = bands(take[:, 1].astype(float), 48000, params[0])
        yield [*params, a[1], a[2], a[3], a[4], a[5], a[6], a[7]]


def batch(group):
    return list(capture(group))


if __name__ == "__main__":
    run.wasm, run.capsule, model = sys.argv[1:]
    assert model in ("continuityProbe", "1527")
    cases = [
        (k, v, g)
        for v in (38, 57, 76, 96, 115, 48, 66, 86, 106)
        for k in (79, 80, 81)
        for g in (
            (0.1, 0.55, 1.0)
            if model == "continuityProbe" and k == 80 and v in (38, 57, 76, 96, 115)
            else (1.0,)
        )
    ]
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["key", "v", "gain", "rms", "high", "edge", "h2", "h3", "h4", "h5"])
    with ThreadPoolExecutor(3) as pool:
        for rows in pool.map(
            batch, [cases[i : i + 5] for i in range(0, len(cases), 5)]
        ):
            writer.writerows(rows)
            sys.stdout.flush()
