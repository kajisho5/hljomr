"""Check the same isolated strikes on the opposite microphone and estimate
the pre-onset noise floor. No new coefficients are fitted to this channel.
"""
import csv
import sys
from pathlib import Path

import numpy as np

from listen import NOTES, db, local, measure, start_index, timing


def rms(x):
    return np.sqrt(np.mean(x*x))


def floor(x, k):
    onset = start_index(x, 44100, 440*2**((k-69)/12))
    # 100 ms ending 50 ms before the onset. Do not pad short prerolls.
    if onset < 6615:
        return None
    noise = rms(x[onset-6615:onset-2205])
    tail = rms(x[onset+38808:onset+45864])
    return round(db(tail/noise), 3) if noise else None


if __name__ == "__main__":
    columns = ["upper", "attack", "body", "late", "tail"]
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(["key", "v", "nearTailAboveFloor", *columns])
    for k, v in NOTES:
        data = local(Path(sys.argv[1]), k, v)
        side = int(k >= 60)
        far = data[:, 1-side]
        out.writerow([k, v, floor(data[:, side], k), measure(far, 44100, k)[3],
                      *timing(far, 44100, k)[:4]])
