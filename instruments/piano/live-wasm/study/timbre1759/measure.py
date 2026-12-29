import csv
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from threading import local

import numpy as np

V = [12, 24, 38, 52, 66, 80, 96, 112, 127]
state = local()


def play(player, n, events):
    if not hasattr(state, "pipes"):
        state.pipes = {}
    if player not in state.pipes:
        state.pipes[player] = subprocess.Popen(
            [player], stdin=subprocess.PIPE, stdout=subprocess.PIPE
        )
    p = state.pipes[player]
    p.stdin.write(
        (str(n) + " " + " ".join(str(x) for e in events for x in e) + "\n").encode()
    )
    p.stdin.flush()
    a = np.frombuffer(p.stdout.read(n * 4), "<f4")
    assert len(a) == n and np.isfinite(a).all()
    return a


def power(x):
    return 10 * np.log10(1e-24 + np.mean(x.astype(float) ** 2))


def metrics(x, key):
    # Relative high band above 1.5 times f0, separating the first four partials in the bass.
    a = x[720:5760]
    f = 440 * 2 ** ((key - 69) / 12)
    s = abs(np.fft.rfft(a * np.hanning(len(a)))) ** 2
    j = int(((4.5 if key < 48 else 1.5) * f) * len(a) / 48000)
    return [
        power(a),
        10 * np.log10((1e-22 + s[j:].sum()) / (1e-22 + s[:j].sum())),
        power(x[17280:23040]) - power(a),
    ]


def run(pair):
    k, v = pair
    x = play(sys.argv[1], 24000, [(0, 1, k, v)])
    return [k, v, *metrics(x, k)]


if __name__ == "__main__":
    with ThreadPoolExecutor(3) as pool, open(sys.argv[2], "w", newline="") as fp:
        w = csv.writer(fp, lineterminator="\n")
        w.writerow(["key", "velocity", "attack", "high", "tail"])
        for row in pool.map(run, [(k, v) for v in V for k in range(21, 109)]):
            w.writerow(row)
            fp.flush()
