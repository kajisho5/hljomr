"""Isolate attack and level changes in the two close microphones."""

import csv
import json
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

script = Path(__file__).with_name("strike.cjs")
wasm, capsule = sys.argv[1:3]
modes = (
    ["normal"]
    if "--normal" in sys.argv
    else ["normal", "previous", "quiet", "rail", "projection", "felt"]
)


def db(power):
    return 10 * np.log10(max(1.0e-24, power))


def measure(job):
    key, _, period = job
    raw = subprocess.check_output(
        ["node", script, wasm], input=json.dumps([[*job, m] for m in modes]).encode()
    )
    wet = subprocess.check_output(["node", capsule, "duet", "close"], input=raw)
    takes = np.frombuffer(wet, "<f4").reshape(len(modes), 57600, 2).astype(float)
    rows = []
    for mode, y in zip(modes, takes, strict=True):
        for j in range(4):
            i = j * period * 48

            def level(x, start, stop, i=i):
                return db(np.mean(x[i + start * 48 : i + stop * 48] ** 2))

            attack = y[i : i + 48 * 45]
            window = np.hanning(len(attack))[:, None]
            power = abs(np.fft.rfft(window * attack, axis=0)) ** 2
            f = np.fft.rfftfreq(len(attack), 1 / 48000)
            hz = 440 * 2 ** ((key - 69) / 12)

            # Keep high fundamentals separate from their upper partials.
            def ratio(mask, power=power):
                return db(power[mask].sum() / power.sum())

            rows.append(
                [
                    *job,
                    mode,
                    j + 1,
                    *np.round(
                        [
                            level(y, 0, 35),
                            level(y, 40, 110),
                            level(y, 115, 170),
                            level(y - takes[0], 0, 35) - level(takes[0], 0, 35),
                            ratio((f >= 2000) & (f < 5000)),
                            ratio(f > 1.5 * hz),
                            ratio(f >= 5000),
                            ratio(abs(f - hz) < max(70, hz * 0.04)),
                        ],
                        5,
                    ),
                ]
            )
    return rows


writer = csv.writer(sys.stdout, lineterminator="\n")
writer.writerow(
    [
        "key",
        "velocity",
        "period",
        "mode",
        "hit",
        "attack",
        "body",
        "tail",
        "difference",
        "presence",
        "upper",
        "top",
        "fundamental",
    ]
)
jobs = [
    (k, v, t) for k in [87, 99, 85, 92, 100, 79] for v in [72, 105] for t in [180, 300]
]
with ThreadPoolExecutor(3) as pool:
    for result in pool.map(measure, jobs):
        writer.writerows(result)
        sys.stdout.flush()
