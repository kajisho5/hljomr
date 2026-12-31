"""Check the isolated strikes from examples/felt.rs at 48 kHz."""
import csv
import sys

import numpy as np


def main():
    raw = sys.stdin.buffer.read()
    x = np.frombuffer(raw, "<f4").astype(float).reshape(4, 2, 2, 72000)
    if not np.isfinite(x).all() or abs(x).max() >= 1:
        raise ValueError("non-finite samples or peak outside range")
    w = csv.writer(sys.stdout, lineterminator="\n")
    w.writerow("midi strength reference_peak felt_peak rms_delta_db relative_difference".split())
    for note, pairs in zip([33, 60, 86, 96], x):
        for strength, (a, b) in zip([.36, .85], pairs):
            if min(abs(a).max(), abs(b).max()) < 1e-5 or np.array_equal(a, b):
                raise ValueError("missing or identical strike")
            rms = 20 * np.log10(np.linalg.norm(b) / np.linalg.norm(a))
            difference = np.linalg.norm(a-b) / np.linalg.norm(a)
            w.writerow([note, strength, *(f"{m:.7f}" for m in (abs(a).max(), abs(b).max(), rms, difference))])


if __name__ == "__main__":
    main()
