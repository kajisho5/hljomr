"""Find duplicate equal-pitch signals even after constant gain or polarity changes."""
import csv
import subprocess
import sys
from itertools import combinations
from pathlib import Path

import numpy as np

NOTES = (48, 60, 72)


def compare(codes, clips, midi):
    if len(codes) < 2 or len(set(codes)) != len(codes):
        raise ValueError("Missing or duplicate instrument IDs")
    x = np.asarray(clips, dtype=np.float64)
    if x.ndim != 2 or x.shape[0] != len(codes) or not np.isfinite(x).all():
        raise ValueError("Invalid audio")
    norm = np.linalg.norm(x, axis=1)
    if np.any(norm < 1e-6):
        raise ValueError("Silent clip")
    x /= norm[:, None]
    similarity = np.abs(x @ x.T)
    np.fill_diagonal(similarity, -1)
    for i, j in combinations(range(len(codes)), 2):
        if similarity[i, j] >= 1 - 1e-10:
            raise ValueError(f"Proportional audio at {midi}: {codes[i]} and {codes[j]}")
    for i, j in enumerate(similarity.argmax(axis=1)):
        yield codes[i], midi, codes[j], f"{similarity[i, j]:.8f}"


def run(binary):
    listing = subprocess.check_output([binary, "list"], text=True)
    codes = sorted(line.split()[1] for line in listing.splitlines())
    expected = sorted(p.parent.name for p in Path(__file__).resolve().parents[2].glob("instruments/*/voice.rs"))
    if len(codes) != 98 or sorted(line.split()[0] for line in listing.splitlines()) != expected:
        raise ValueError("Incomplete instrument bank")
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(["code", "midi", "nearest", "absolute_cosine"])
    for midi in NOTES:
        clips = []
        for code in codes:
            raw = subprocess.check_output([binary, code, str(midi), "0.61"])
            if len(raw) != 96000 * 4:
                raise ValueError(f"Wrong clip duration for {code}")
            clips.append(np.frombuffer(raw, "<f4"))
        out.writerows(compare(codes, clips, midi))


if __name__ == "__main__":
    run(sys.argv[1])
