"""One synthesized key per take. The three radiators are summed before capture."""
from pathlib import Path
import subprocess
import sys

import numpy as np

script = Path(__file__).with_name("notes.cjs")


def rms(x):
    return np.linalg.norm(x) / np.sqrt(len(x))


def db(x):
    return 20 * np.log10(max(x, 1e-10))


print("mask,key,velocity,peak_hz,early_dbfs,tail_db,upper_db,lower_db,upper_tail_db")
for mask in [0, 2097151]:
    data = subprocess.check_output(["node", script, sys.argv[1], str(mask)])
    rows = np.frombuffer(data, dtype="<f4").reshape(2, 6, 28800, 3)
    assert np.isfinite(rows).all()
    for events, v in zip(rows.sum(-1), [38, 115]):
        for a, key in zip(events, [69, 84, 90, 96, 102, 108]):
            f = 440 * 2 ** ((key - 69) / 12)
            early = a[960:8640]
            b = abs(np.fft.rfft(early * np.hanning(len(early)), 48000))
            lo, hi = int(f * .97), int(f * 1.06)
            band = np.linalg.norm(b[lo:hi])
            assert band > 0 and rms(a[-7680:]) > 0
            tail = abs(np.fft.rfft(a[-7680:] * np.hanning(7680), 48000))
            print(mask, key, v, lo + np.argmax(b[lo:hi]),
                  *np.round([db(rms(early)), db(rms(a[-7680:]) / rms(early)),
                             db(np.linalg.norm(b[int(1.5*f):20000]) / band),
                             db(np.linalg.norm(b[80:int(.8*f)]) / band),
                             db(np.linalg.norm(tail[int(1.5*f):20000]) / np.linalg.norm(tail[lo:hi]))], 3), sep=",")
