"""EXP1199. Can a static change in second-mode damping fix both windows?"""

import csv
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np
import study


def ratio(x, start, time):
    f = 440 * 2 ** ((86 - 69) / 12)
    i = round((start + time) * 48)
    p = abs(np.fft.rfft(x[i : i + 7680] * np.hanning(7680), 48000)) ** 2
    return 10 * np.log10(
        p[round(1.5 * f) : 20000].sum() / p[round(0.96 * f) : round(1.06 * f)].sum()
    )


def batch(group):
    v, level = group
    losses = [0.12, 0.35, 0.55, 0.78, 1.0, 1.35]
    trials = [[1200, 7, [86], v, [0.08, 0.09, level, loss]] for loss in losses]
    results = []
    for y, loss in zip(study.render(trials), losses):
        x = y[:, 1].astype(float)
        start = study.inspect(x, 48000, 86)[9]
        results.append(
            [
                1199,
                86,
                v,
                level,
                loss,
                *[
                    round(ratio(x, start, t) - float(ref[86, v][col]), 4)
                    for t, col in zip([20, 200], ["u20", "u200"])
                ],
            ]
        )
    return results


if __name__ == "__main__":
    study.wasm, study.mic = sys.argv[1:]
    with (study.root.parent / "soft" / "ref.csv").open() as stream:
        ref = {(int(r["key"]), int(r["v"])): r for r in csv.DictReader(stream)}
    w = csv.writer(sys.stdout, lineterminator="\n")
    w.writerow(["id", "key", "v", "level", "loss", "err20", "err200"])
    with ThreadPoolExecutor(3) as pool:
        for data in pool.map(
            batch, [(v, l) for v in [76, 115] for l in [0.46, 0.65, 0.85, 1.0]]
        ):
            w.writerows(data)
