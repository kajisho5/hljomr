"""Summarize two raw full-strength grid runs. Inputs ordered by voice and MIDI."""
import csv
import math
import sys
from itertools import product
from pathlib import Path


def read(path):
    with open(path, encoding="utf8") as stream:
        rows = list(csv.DictReader(stream))
    root = Path(__file__).resolve().parents[2]
    names = sorted(f.parent.name for f in (root / "instruments").glob("*/voice.rs"))
    if len(names) != 98 or [(r["name"], int(r["midi"])) for r in rows] != list(product(names, range(24, 97))):
        raise ValueError("Missing or reordered instruments and notes")
    for r in rows:
        if not (0 < float(r["attack_peak"]) <= float(r["peak"]) < math.inf):
            raise ValueError(f"Invalid peaks in {r}")
    return rows


def main(before, after):
    old, new = read(before), read(after)
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(["instrument", "before_attack_over", "after_attack_over", "before_over",
                  "after_over", "before_max", "before_midi", "after_max", "after_midi"])
    for i in range(0, len(old), 73):
        a, b = old[i:i+73], new[i:i+73]
        counts = [sum(float(r[col]) >= 1 for r in group)
                  for col in ("attack_peak", "peak") for group in (a, b)]
        peaks = [max(group, key=lambda r: float(r["peak"])) for group in (a, b)]
        out.writerow([a[0]["name"], *counts, *(r[key] for r in peaks for key in ("peak", "midi"))])
    if any(float(r["peak"]) >= 1 for r in new):
        raise ValueError("Excessive pre-protection output")


if __name__ == "__main__":
    if len(sys.argv) == 2:
        rows = read(sys.argv[1])
        excess = [(r["name"], r["midi"], r["peak"]) for r in rows if float(r["peak"]) >= 1]
        if excess:
            raise ValueError(f"Excess before output protection: {excess}")
        print(f"{len(rows)} raw peaks below full scale")
    else:
        main(*sys.argv[1:])
